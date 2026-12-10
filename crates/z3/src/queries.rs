use crate::Answer;
use crate::budget::Budget;
use crate::fixedpoint::Program;
use crate::horn::{body, kind_code};
use anyhow::{Context as _, Result, ensure};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;
use z3::ast::{Ast, Dynamic};
use z3::{AstKind, DeclKind};

pub(crate) struct Target {
    id: String,
    term: Dynamic,
}

pub(crate) fn targets(program: &Program, queries: &[Dynamic]) -> Result<Vec<Target>> {
    ensure!(
        !queries.is_empty(),
        "Expected at least one fixedpoint query"
    );
    let mut seen = HashSet::new();

    let distinct: Vec<_> = queries
        .iter()
        .filter(|q| seen.insert((*q).clone()))
        .map(|q| Target {
            id: q.to_string(),
            term: q.clone(),
        })
        .collect();

    if distinct.len() != 1 || !nullary_predicate(&distinct[0].term) {
        return Ok(distinct);
    }

    let rules = program.rules()?;
    let relation_kind = kind_code(&distinct[0].term);
    let mut incoming = HashMap::<Dynamic, Vec<(usize, Option<Dynamic>)>>::new();

    for (index, formula) in rules.iter().enumerate() {
        let mut rule = formula.clone();

        while rule.kind() == AstKind::Quantifier {
            rule = body(&rule);
        }

        let (head, premise) = if kind_code(&rule) == Some(DeclKind::Implies as u32) {
            (rule.nth_child(1).unwrap(), rule.nth_child(0))
        } else {
            (rule, None)
        };

        // A noncanonical head (such as a nested implication) can also derive
        // the query. Keep the original unless all its definitions are known.
        if kind_code(&head) != relation_kind {
            return Ok(distinct);
        }

        if nullary_predicate(&head) {
            incoming
                .entry(head)
                .or_default()
                .push((index, premise.filter(nullary_predicate)));
        }
    }

    let mut head = &distinct[0].term;
    seen.clear();

    while seen.insert(head.clone()) {
        match incoming.get(head).map(Vec::as_slice) {
            Some([(_, Some(pred))]) => head = pred,
            Some(edges) if edges.len() > 1 => {
                return edges
                    .iter()
                    .map(|(index, _)| {
                        let number = index + 1;
                        Ok(Target {
                            id: format!("rule-{number}"),
                            term: program.rule_target(&rules[*index], u32::try_from(number)?)?,
                        })
                    })
                    .collect();
            }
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QueryOutcome {
    Pending,
    Proved,
    Reachable,
    Unknown(String),
}

impl QueryOutcome {
    pub fn needs_proof(&self) -> bool {
        matches!(self, Self::Pending | Self::Unknown(_))
    }
}

/// Proofs belong to one verification run over immutable Horn rules.
pub struct QueryRun {
    pub(crate) source: String,
    outcomes: BTreeMap<String, Mutex<QueryOutcome>>,
}

impl QueryRun {
    pub fn new(source: &str) -> Result<Self> {
        let (program, queries) = Program::parse(source)?;
        let outcomes = targets(&program, &queries)?
            .into_iter()
            .map(|q| (q.id, Mutex::new(QueryOutcome::Pending)))
            .collect();

        Ok(Self {
            source: source.to_owned(),
            outcomes,
        })
    }

    pub fn counts(&self) -> (usize, usize) {
        let proved = self
            .outcomes
            .values()
            .filter(|p| *p.lock().unwrap() == QueryOutcome::Proved)
            .count();

        (proved, self.outcomes.len())
    }

    pub fn outcomes(&self) -> BTreeMap<&str, QueryOutcome> {
        self.outcomes
            .iter()
            .map(|(name, outcome)| (name.as_str(), outcome.lock().unwrap().clone()))
            .collect()
    }

    pub(crate) fn check_pending(
        &self,
        queries: &[Target],
        budget: Budget,
        mut check: impl FnMut(&Dynamic, Option<Duration>) -> Result<Answer<()>>,
    ) -> Result<Answer<()>> {
        ensure!(queries.len() == self.outcomes.len(), "Query set changed");
        let mut pending = Vec::new();
        let mut result = Answer::Unsat;

        for query in queries {
            let state = self.outcomes.get(&query.id).context("Query set changed")?;

            match *state.lock().unwrap() {
                QueryOutcome::Reachable => result = Answer::Sat(()),
                QueryOutcome::Proved => {}
                _ => pending.push((&query.term, state)),
            }
        }

        for (i, (query, state)) in pending.iter().enumerate() {
            let remaining = budget.remaining();

            if remaining.is_some_and(|d| d.is_zero()) {
                return Ok(match result {
                    Answer::Sat(()) => result,
                    _ => Answer::Unknown("Wall-clock budget exhausted".into()),
                });
            }

            let count = u32::try_from(pending.len() - i).unwrap_or(u32::MAX);
            let slice = remaining.map(|d| d / count);
            let answer = check(query, slice);
            let mut outcome = state.lock().unwrap();

            // Concurrent calls share terminal results. An inconclusive attempt
            // may update the diagnostic only while the target is unresolved.
            if outcome.needs_proof() {
                *outcome = match &answer {
                    Ok(Answer::Unsat) => QueryOutcome::Proved,
                    Ok(Answer::Sat(())) => QueryOutcome::Reachable,
                    Ok(Answer::Unknown(reason)) => QueryOutcome::Unknown(reason.clone()),
                    Err(error) => QueryOutcome::Unknown(format!("{error:#}")),
                };
            }

            answer?;

            match &*outcome {
                QueryOutcome::Reachable => result = Answer::Sat(()),
                QueryOutcome::Unknown(reason) if !matches!(result, Answer::Sat(())) => {
                    result = Answer::Unknown(reason.clone());
                }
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
                if query == &queries[0].term {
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
                assert_eq!(query, &queries[1].term);
                Ok(Answer::Unsat)
            })
            .unwrap();

        assert!(matches!(second, Answer::Unsat));
        assert_eq!(run.counts(), (2, 2));
    }

    #[test]
    fn reachable_targets_leave_inconclusive_targets_open_for_another_attempt() {
        let source = "(declare-rel hit ()) (declare-rel open ()) (declare-rel safe ())
            (query hit) (query open) (query safe)";
        let run = QueryRun::new(source).unwrap();
        let (program, original) = Program::parse(source).unwrap();
        let queries = targets(&program, &original).unwrap();
        let budget = Budget::new(Duration::from_secs(1), 0);
        assert!(run.outcomes().values().all(|s| *s == QueryOutcome::Pending));

        let first = run
            .check_pending(&queries, budget, |query, _| {
                Ok(match query.to_string().as_str() {
                    "hit" => Answer::Sat(()),
                    "open" => Answer::Unknown("timeout".into()),
                    "safe" => Answer::Unsat,
                    _ => unreachable!(),
                })
            })
            .unwrap();

        assert!(matches!(first, Answer::Sat(())));
        let states = run.outcomes();
        assert_eq!(states["hit"], QueryOutcome::Reachable);
        assert_eq!(states["open"], QueryOutcome::Unknown("timeout".into()));
        assert_eq!(states["safe"], QueryOutcome::Proved);

        let second = run
            .check_pending(&queries, budget, |query, _| {
                assert_eq!(query.to_string(), "open");
                Ok(Answer::Unsat)
            })
            .unwrap();

        assert!(matches!(second, Answer::Sat(())));
        assert_eq!(run.counts(), (2, 3));
        assert_eq!(run.outcomes()["open"], QueryOutcome::Proved);
    }

    #[test]
    fn incoming_rules_keep_their_guards_binders_facts_and_recursive_premises() {
        let source = "(declare-rel state (Int)) (declare-rel error ()) (declare-rel exit ())
            (declare-var x Int) (rule (state 3))
            (rule (=> (and (state x) (< x 3)) error))
            (rule (=> (and (state x) (= x 3)) error))
            (rule error) (rule (=> error error)) (rule (=> error exit)) (query exit)";
        let (program, original) = Program::parse(source).unwrap();
        let queries = targets(&program, &original).unwrap();
        let run = QueryRun::new(source).unwrap();
        program.configure(false, false).unwrap();

        run.check_pending(&queries, Budget::new(None, 0), |query, timeout| {
            assert!(timeout.is_none());
            program.query(query)
        })
        .unwrap();

        assert_eq!(
            run.outcomes(),
            BTreeMap::from([
                ("rule-2", QueryOutcome::Proved),
                ("rule-3", QueryOutcome::Reachable),
                ("rule-4", QueryOutcome::Reachable),
                ("rule-5", QueryOutcome::Reachable),
            ])
        );
    }

    #[test]
    fn guarded_forwarding_cycles_and_noncanonical_heads_preserve_the_original_query() {
        for rules in [
            "(rule (=> a b)) (rule b) (rule (=> (and b false) error))",
            "(rule (=> a error)) (rule (=> error a))",
            "(rule (=> a error)) (rule (=> b error)) (rule (=> true (=> true error)))",
        ] {
            let source = format!(
                "(declare-rel a ()) (declare-rel b ()) (declare-rel error ()) {rules} (query error)"
            );

            let (program, queries) = Program::parse(&source).unwrap();
            let split = targets(&program, &queries).unwrap();
            assert_eq!(split.len(), 1);
            assert_eq!(split[0].term, queries[0]);
        }
    }
}
