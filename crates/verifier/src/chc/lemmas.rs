use super::Problem;
use super::expression::{Predicates, Variables, infer};
use super::sexpr::{Expr, parse};
use anyhow::{Context, Result, bail, ensure};
use inductir_protocol::Interpretation;
use std::collections::BTreeMap;
use std::fmt::Write as _;

pub(crate) struct LemmaPlan {
    pub prelude: String,
    pub obligations: Vec<String>,
    pub source: String,
}

impl LemmaPlan {
    pub fn build(problem: &Problem, lemmas: &[Interpretation]) -> Result<Self> {
        let task = problem.task();
        let mut definitions = BTreeMap::new();

        for lemma in lemmas {
            let name = lemma.predicate_id.as_str();

            let signature = task
                .predicates
                .get(name)
                .with_context(|| format!("Unknown predicate {name}"))?;

            let variables: Variables = signature
                .iter()
                .enumerate()
                .map(|(i, sort)| (format!("arg{i}"), sort.clone()))
                .collect();

            let parsed = parse(&lemma.expression)?;

            let [body] = parsed.as_slice() else {
                bail!("Expected one expression for {name}");
            };

            ensure!(
                infer(body, &variables, &Predicates::new())? == "Bool",
                "Expected Boolean interpretation for {name}"
            );

            let params = signature
                .iter()
                .enumerate()
                .map(|(i, sort)| format!("(arg{i} {sort})"))
                .collect::<Vec<_>>()
                .join(" ");

            ensure!(
                definitions
                    .insert(name, format!("({params}) Bool {body}"))
                    .is_none(),
                "Duplicate interpretation for {name}"
            );
        }

        let mut prelude = String::new();
        let mut names = BTreeMap::new();
        let mut guards = String::new();

        for (index, (name, signature)) in task.predicates.iter().enumerate() {
            if let Some(definition) = definitions.get(name.as_str()) {
                let guard = format!("@inductir.lemma.{index}");
                writeln!(prelude, "(define-fun {name} {definition})")?;
                writeln!(guards, "(define-fun {guard} {definition})")?;
                names.insert(name.as_str(), guard);
            } else {
                // Unspecified relations contribute no assumptions to induction.
                let params = signature
                    .iter()
                    .enumerate()
                    .map(|(i, sort)| format!("(arg{i} {sort})"))
                    .collect::<Vec<_>>()
                    .join(" ");

                writeln!(prelude, "(define-fun {name} ({params}) Bool true)")?;
            }
        }

        for (name, sort) in &task.declarations {
            writeln!(prelude, "(declare-const {name} {sort})")?;
        }

        let mut source = String::new();
        let mut obligations = Vec::new();

        for command in parse(problem.source())? {
            let (op, args) = command.list()?.split_first().context("Empty command")?;

            if matches!(op.atom()?, "rule" | "query") {
                source.push_str(&std::mem::take(&mut guards));
            }

            if let ("rule", [rule]) = (op.atom()?, args)
                && let Some(guarded) = guard_rule(rule, &names)?
            {
                // Prove the original rule in the proposed joint interpretation.
                // Its verified head lemma can then guard the rule without losing
                // any reachable tuple from the original least fixed point.
                obligations.push(format!("(not {rule})"));
                writeln!(source, "(rule {guarded})")?;
            } else {
                writeln!(source, "{command}")?;
            }
        }

        Ok(Self {
            prelude,
            obligations,
            source,
        })
    }
}

fn guard_rule(rule: &Expr, names: &BTreeMap<&str, String>) -> Result<Option<String>> {
    if let Ok([op, bindings, inner]) = rule.list()
        && op.atom()? == "let"
    {
        return Ok(guard_rule(inner, names)?.map(|body| format!("(let {bindings} {body})")));
    }

    let (premise, head) = match rule.list() {
        Ok([op, premise, head]) if op.atom()? == "=>" => (Some(premise), head),
        _ => (None, rule),
    };

    let (name, args) = match head {
        Expr::Atom(name) => (name.as_str(), &[][..]),
        Expr::List(items) => {
            let (name, args) = items.split_first().context("Empty rule head")?;
            (name.atom()?, args)
        }
    };

    let Some(guard_name) = names.get(name) else {
        return Ok(None);
    };

    let guard = if args.is_empty() {
        guard_name.clone()
    } else {
        let args = args.iter().map(ToString::to_string).collect::<Vec<_>>();
        format!("({guard_name} {})", args.join(" "))
    };

    let premise = match premise {
        Some(body) => format!("(and {body} {guard})"),
        None => guard,
    };

    Ok(Some(format!("(=> {premise} {head})")))
}
