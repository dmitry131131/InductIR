use crate::Answer;
use crate::budget::Budget;
use crate::fixedpoint::Program;
use crate::horn::{body, kind_code};
use anyhow::{Context as _, Result, ensure};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use z3::ast::{Ast, Dynamic};
use z3::{AstKind, DeclKind};

// A nullary error predicate can be an unconditional union of predecessor
// blocks. Only split when proving the entire union empty is equivalent.
pub(crate) fn targets(program: &Program, queries: &[Dynamic]) -> Result<Vec<Dynamic>> {
    ensure!(
        !queries.is_empty(),
        "Expected at least one fixedpoint query"
    );
    let mut seen = HashSet::new();
    let distinct: Vec<_> = queries
        .iter()
        .filter(|q| seen.insert((*q).clone()))
        .cloned()
        .collect();

    if distinct.len() != 1 || !nullary_predicate(&distinct[0]) {
        return Ok(distinct);
    }

    let relation_kind = kind_code(&distinct[0]);
    let mut incoming: HashMap<Dynamic, Option<Vec<Dynamic>>> = HashMap::new();

    for formula in program.rules()? {
        let mut rule = formula;

        while rule.kind() == AstKind::Quantifier {
            rule = body(&rule);
        }

        let (head, premise) = if kind_code(&rule) == Some(DeclKind::Implies as u32) {
            (rule.nth_child(1).unwrap(), rule.nth_child(0))
        } else {
            (rule, None)
        };

        // Spacer also accepts nested implications. A noncanonical head may
        // derive the target, so its original query must stay intact.
        if kind_code(&head) != relation_kind {
            return Ok(distinct);
        }

        if nullary_predicate(&head) {
            let edges = incoming.entry(head).or_insert_with(|| Some(Vec::new()));

            match premise.filter(nullary_predicate) {
                Some(pred) => {
                    if let Some(preds) = edges
                        && !preds.contains(&pred)
                    {
                        preds.push(pred);
                    }
                }
                None => *edges = None,
            }
        }
    }

    let mut head = &distinct[0];
    seen.clear();

    while seen.insert(head.clone()) {
        match incoming.get(head) {
            Some(Some(preds)) if preds.len() == 1 => head = &preds[0],
            Some(Some(preds)) if preds.len() > 1 => return Ok(preds.clone()),
            _ => break,
        }
    }

    Ok(distinct)
}

fn nullary_predicate(term: &Dynamic) -> bool {
    term.kind() == AstKind::App
        && term.num_children() == 0
        && term.as_bool().is_some_and(|b| b.as_bool().is_none())
}

/// Proofs belong to one verification run over immutable Horn rules.
pub struct QueryRun {
    pub(crate) source: String,
    proved: HashMap<String, AtomicBool>,
}

impl QueryRun {
    pub fn new(source: &str) -> Result<Self> {
        let (program, queries) = Program::parse(source)?;
        let proved = targets(&program, &queries)?
            .into_iter()
            .map(|q| (q.to_string(), AtomicBool::new(false)))
            .collect();

        Ok(Self {
            source: source.to_owned(),
            proved,
        })
    }

    pub fn counts(&self) -> (usize, usize) {
        let proved = self
            .proved
            .values()
            .filter(|p| p.load(Ordering::Acquire))
            .count();

        (proved, self.proved.len())
    }

    pub(crate) fn check_pending(
        &self,
        queries: &[Dynamic],
        budget: Budget,
        mut check: impl FnMut(&Dynamic, Duration) -> Result<Answer<()>>,
    ) -> Result<Answer<()>> {
        ensure!(queries.len() == self.proved.len(), "Query set changed");
        let mut pending = Vec::new();

        for query in queries {
            let proved = self
                .proved
                .get(&query.to_string())
                .context("Query set changed")?;

            if !proved.load(Ordering::Acquire) {
                pending.push((query, proved));
            }
        }

        let mut result = Answer::Unsat;

        for (i, (query, proved)) in pending.iter().enumerate() {
            let remaining = budget.remaining();

            if remaining.is_zero() {
                return Ok(Answer::Unknown("Wall-clock budget exhausted".into()));
            }

            let slice = remaining / u32::try_from(pending.len() - i).unwrap_or(u32::MAX);

            match check(query, slice)? {
                Answer::Unsat => proved.store(true, Ordering::Release),
                Answer::Sat(()) => result = Answer::Sat(()),
                unknown if !matches!(result, Answer::Sat(())) => result = unknown,
                _ => {}
            }
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separate_attempts_prove_the_union_and_skip_previous_proofs() {
        let source = "(declare-rel left ()) (declare-rel right ()) (declare-rel error ())
            (declare-rel exit ()) (rule (=> error exit)) (rule (=> left error))
            (rule (=> right error)) (query exit)";
        let run = QueryRun::new(source).unwrap();
        let (program, original) = Program::parse(source).unwrap();
        let queries = targets(&program, &original).unwrap();
        let budget = Budget::new(Duration::from_secs(1), 0);

        let first = run
            .check_pending(&queries, budget, |query, _| {
                if query.to_string() == "left" {
                    Ok(Answer::Unsat)
                } else {
                    Ok(Answer::Unknown("timeout".into()))
                }
            })
            .unwrap();

        assert!(matches!(first, Answer::Unknown(_)));
        assert_eq!(run.counts(), (1, 2));

        let second = run
            .check_pending(&queries, budget, |query, _| {
                assert_eq!(query.to_string(), "right");
                Ok(Answer::Unsat)
            })
            .unwrap();

        assert!(matches!(second, Answer::Unsat));
        assert_eq!(run.counts(), (2, 2));
    }

    #[test]
    fn guarded_edges_and_facts_keep_the_original_goal() {
        for extra in [
            "(rule error)",
            "(rule (=> (and a b) error))",
            "(rule (=> true (=> true error)))",
        ] {
            let source = format!(
                "(declare-rel a ()) (declare-rel b ()) (declare-rel error ())
                (rule (=> a error)) (rule (=> b error)) {extra} (query error)"
            );
            let (program, queries) = Program::parse(&source).unwrap();
            assert_eq!(targets(&program, &queries).unwrap(), queries);
        }
    }
}
