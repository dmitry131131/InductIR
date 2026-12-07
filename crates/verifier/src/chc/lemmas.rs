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
    pub query_premises: Option<Vec<String>>,
}

impl LemmaPlan {
    pub fn build(problem: &Problem, lemmas: &[Interpretation]) -> Result<Self> {
        let task = problem.task();
        let mut definitions = BTreeMap::new();
        let mut query_premises = None;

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

            let parsed =
                parse(&lemma.expression).with_context(|| format!("Invalid lemma for {name}"))?;

            let [body] = parsed.as_slice() else {
                bail!("Expected one expression for {name}");
            };

            ensure!(
                infer(body, &variables, &Predicates::new())
                    .with_context(|| format!("Invalid lemma for {name}"))?
                    == "Bool",
                "Expected Boolean interpretation for {name}"
            );

            let params = signature
                .iter()
                .enumerate()
                .map(|(i, sort)| format!("(arg{i} {sort})"))
                .collect::<Vec<_>>()
                .join(" ");

            let quantified = contains_forall(body);

            if quantified {
                query_premises.get_or_insert_with(Vec::new);
            }

            ensure!(
                definitions
                    .insert(name, (format!("({params}) Bool {body}"), quantified))
                    .is_none(),
                "Duplicate interpretation for {name}"
            );
        }

        let mut prelude = String::new();
        let mut names = BTreeMap::new();
        let mut guards = String::new();

        for (index, (name, signature)) in task.predicates.iter().enumerate() {
            if let Some((definition, quantified)) = definitions.get(name.as_str()) {
                writeln!(prelude, "(define-fun {name} {definition})")?;

                if !quantified {
                    let guard = format!("@inductir.lemma.{index}");
                    writeln!(guards, "(define-fun {guard} {definition})")?;
                    names.insert(name.as_str(), guard);
                }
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

            if let ("rule", [rule]) = (op.atom()?, args) {
                let parts = Rule::parse(rule)?;

                if definitions.contains_key(parts.name) {
                    obligations.push(rule.to_string());
                }

                if parts.name == task.query
                    && let Some(premises) = &mut query_premises
                {
                    let premise = parts
                        .premise
                        .map_or_else(|| "true".into(), ToString::to_string);
                    premises.push(parts.with_bindings(premise));
                }

                if let Some(guard) = names.get(parts.name) {
                    writeln!(source, "(rule {})", parts.guarded(guard))?;
                    continue;
                }
            }

            writeln!(source, "{command}")?;
        }

        Ok(Self {
            prelude,
            obligations,
            source,
            query_premises,
        })
    }
}

fn contains_forall(expr: &Expr) -> bool {
    let Expr::List(items) = expr else {
        return false;
    };

    items
        .first()
        .is_some_and(|op| op.atom().ok() == Some("forall"))
        || items.iter().any(contains_forall)
}

struct Rule<'a> {
    bindings: Vec<&'a Expr>,
    premise: Option<&'a Expr>,
    head: &'a Expr,
    name: &'a str,
    args: &'a [Expr],
}

impl<'a> Rule<'a> {
    fn parse(mut rule: &'a Expr) -> Result<Self> {
        let mut bindings = Vec::new();

        while let Ok([op, scope, inner]) = rule.list()
            && op.atom()? == "let"
        {
            bindings.push(scope);
            rule = inner;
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

        Ok(Self {
            bindings,
            premise,
            head,
            name,
            args,
        })
    }

    fn with_bindings(&self, mut body: String) -> String {
        for scope in self.bindings.iter().rev() {
            body = format!("(let {scope} {body})");
        }

        body
    }

    fn guarded(&self, guard: &str) -> String {
        let guard = if self.args.is_empty() {
            guard.to_owned()
        } else {
            let args = self
                .args
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>();
            format!("({guard} {})", args.join(" "))
        };

        let premise = match self.premise {
            Some(body) => format!("(and {body} {guard})"),
            None => guard,
        };

        self.with_bindings(format!("(=> {premise} {})", self.head))
    }
}
