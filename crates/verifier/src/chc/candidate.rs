use super::Problem;
use super::expression::{Predicates, Variables, infer};
use super::sexpr::parse;
use anyhow::{Context, Result, bail, ensure};
use inductir_protocol::{CandidateSet, CheckKind, Obligation, SCHEMA_VERSION};
use std::collections::BTreeSet;
use std::fmt::Write as _;

pub(crate) struct CandidatePlan {
    pub prelude: String,
    pub obligations: Vec<Obligation>,
}

impl CandidatePlan {
    pub fn build(problem: &Problem, candidate: &CandidateSet) -> Result<Self> {
        let task = problem.task();
        let mut script = definitions(problem, candidate)?;

        for (var, sort) in &task.declarations {
            writeln!(script, "(declare-const {var} {sort})")?;
        }

        let mut query_args = Vec::new();

        for (index, sort) in task.predicates[&task.query].iter().enumerate() {
            let name = format!("@inductir.query.{index}");
            writeln!(script, "(declare-const {name} {sort})")?;
            query_args.push(name);
        }

        let query = if query_args.is_empty() {
            task.query.clone()
        } else {
            format!("({} {})", task.query, query_args.join(" "))
        };

        let obligations = task
            .clauses
            .iter()
            .map(|clause| Obligation {
                id: clause.id.clone(),
                kind: clause.kind,
                assertion: format!("(not {})", clause.expression),
            })
            .chain(std::iter::once(Obligation {
                id: "query".into(),
                kind: CheckKind::Safety,
                assertion: query,
            }))
            .collect();

        Ok(Self {
            prelude: script,
            obligations,
        })
    }
}

fn definitions(problem: &Problem, candidate: &CandidateSet) -> Result<String> {
    let task = problem.task();

    ensure!(
        candidate.schema_version == SCHEMA_VERSION,
        "Unsupported candidate schema"
    );

    ensure!(
        candidate.task_id == task.task_id && candidate.chc_digest == task.chc_digest,
        "Candidate task or digest mismatch"
    );

    let mut seen = BTreeSet::new();
    let mut script = String::new();

    for interpretation in &candidate.interpretations {
        let name = &interpretation.predicate_id;

        let signature = task
            .predicates
            .get(name)
            .with_context(|| format!("Unknown predicate {name}"))?;

        ensure!(seen.insert(name), "Duplicate interpretation for {name}");

        let vars: Variables = signature
            .iter()
            .enumerate()
            .map(|(i, sort)| (format!("arg{i}"), sort.clone()))
            .collect();

        let parsed = parse(&interpretation.expression)?;

        let [body] = parsed.as_slice() else {
            bail!("Expected one expression for {name}")
        };

        ensure!(
            infer(body, &vars, &Predicates::new())
                .with_context(|| format!("Interpretation of {name}"))?
                == "Bool",
            "Expected Boolean interpretation for {name}"
        );

        let params = signature
            .iter()
            .enumerate()
            .map(|(i, sort)| format!("(arg{i} {sort})"))
            .collect::<Vec<_>>()
            .join(" ");

        writeln!(script, "(define-fun {name} ({params}) Bool {body})")?;
    }

    ensure!(
        seen.len() == task.predicates.len(),
        "Missing predicate interpretation"
    );

    Ok(script)
}
