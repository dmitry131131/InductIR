use super::expression::{Predicates, Variables, infer, sort, symbol};
use super::sexpr::{Expr, parse};
use anyhow::{Context, Result, bail, ensure};
use inductir_protocol::{CheckKind, Clause, SCHEMA_VERSION, VerificationTask};
use inductir_seahorn::Export;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub struct Problem {
    source: String,
    pub(super) task: VerificationTask,
}

impl Problem {
    pub fn from_seahorn(id: &str, export: Export) -> Result<(Self, String)> {
        let mut problem = Self::parse(id, export.smtlib)?;
        problem.task.input_digest = digest(&export.original_bitcode);
        problem.task.entry_point = Some("main".into());
        problem.task.frontend_command = export.frontend_command;
        problem.task.export_command = export.export_command;
        Ok((problem, export.log))
    }

    pub fn parse(id: &str, source: String) -> Result<Self> {
        let mut declarations = Variables::new();
        let mut predicates = Predicates::new();
        let mut clauses = Vec::new();
        let mut query = None;
        let mut heads = Vec::new();

        for command in parse(&source)? {
            ensure!(
                query.is_none(),
                "Expected the query to be the final command"
            );

            let (op, args) = command.list()?.split_first().context("Empty SMT command")?;

            match (op.atom()?, args) {
                ("set-logic", [logic]) if logic.atom()? == "HORN" && clauses.is_empty() => {}
                ("set-info", [key, val])
                    if key.atom()?.starts_with(':') && val.atom()?.starts_with('"') => {}
                ("declare-var" | "declare-rel", [name, signature]) => {
                    let name = symbol(name)?;

                    ensure!(
                        !declarations.contains_key(name) && !predicates.contains_key(name),
                        "Duplicate declaration {name}"
                    );

                    if op.atom()? == "declare-var" {
                        declarations.insert(name.into(), sort(signature)?);
                    } else {
                        let sorts = signature.list()?.iter().map(sort).collect::<Result<_>>()?;
                        predicates.insert(name.into(), sorts);
                    }
                }
                ("rule", [rule]) => {
                    let id = format!("rule-{}", clauses.len() + 1);

                    ensure!(
                        infer(rule, &declarations, &predicates).with_context(|| id.clone())?
                            == "Bool",
                        "Expected Boolean rule {id}"
                    );

                    let (head, kind) = rule_head(rule, &predicates)?;

                    clauses.push(Clause {
                        id,
                        kind,
                        expression: rule.to_string(),
                    });

                    heads.push(head.to_owned());
                }
                ("query", [name]) => {
                    let name = name.atom()?;

                    ensure!(
                        predicates.contains_key(name),
                        "Expected a query on a declared relation"
                    );

                    query = Some(name.to_string());
                }
                _ => bail!("Unsupported SMT command {op} or unsupported arguments"),
            }
        }

        let query = query.context("Missing fixedpoint query")?;

        for (clause, head) in clauses.iter_mut().zip(heads) {
            if head == query || head == "false" {
                clause.kind = CheckKind::Safety;
            }
        }

        let chc_digest = digest(source.as_bytes());

        let task = VerificationTask {
            schema_version: SCHEMA_VERSION,
            task_id: id.into(),
            input_digest: chc_digest.clone(),
            chc_digest,
            property: format!("Unreachability of {query}"),
            entry_point: None,
            export_command: Vec::new(),
            frontend_command: Vec::new(),
            declarations,
            predicates,
            clauses,
            query,
        };

        Ok(Self { source, task })
    }

    pub fn task(&self) -> &VerificationTask {
        &self.task
    }

    pub fn source(&self) -> &str {
        &self.source
    }
}

// A model of positive Horn clauses overapproximates every reachable tuple.
// Track relational let-bindings so negating a hidden relation cannot certify safety.
fn rule_head<'a>(mut rule: &'a Expr, preds: &Predicates) -> Result<(&'a str, CheckKind)> {
    let mut relations = preds.keys().map(String::as_str).collect::<BTreeSet<_>>();

    while let Ok([op, bindings, body]) = rule.list() {
        if op.atom()? != "let" {
            break;
        }

        relations = let_relations(bindings, &relations)?;
        rule = body;
    }

    let mut kind = CheckKind::Initialization;

    if let Ok([op, body, head]) = rule.list()
        && op.atom()? == "=>"
    {
        if has_relation(body, &relations)? {
            kind = CheckKind::Consecution;
        }

        rule = head;
    }

    let head = match rule {
        Expr::Atom(name) => name.as_str(),
        Expr::List(items) => {
            let (head, args) = items.split_first().context("Empty head")?;

            for arg in args {
                ensure!(
                    !has_relation(arg, &relations)?,
                    "Relation inside head argument"
                );
            }

            head.atom()?
        }
    };

    ensure!(
        head == "false" || preds.contains_key(head),
        "Unsupported Horn clause head {head}"
    );

    Ok((head, kind))
}

fn let_relations<'a>(bindings: &'a Expr, outer: &BTreeSet<&'a str>) -> Result<BTreeSet<&'a str>> {
    let mut scope = outer.clone();

    for binding in bindings.list()? {
        let [name, value] = binding.list()? else {
            bail!("Invalid let binding")
        };

        let name = name.atom()?;

        if has_relation(value, outer)? {
            scope.insert(name);
        } else {
            scope.remove(name);
        }
    }

    Ok(scope)
}

fn has_relation<'a>(expr: &'a Expr, relations: &BTreeSet<&'a str>) -> Result<bool> {
    let Expr::List(items) = expr else {
        return Ok(relations.contains(expr.atom()?));
    };

    let (op, args) = items.split_first().context("Empty expression")?;
    let op = op.atom()?;

    if let ("let", [bindings, body]) = (op, args) {
        return has_relation(body, &let_relations(bindings, relations)?);
    }

    if let ("forall", [bindings, body]) = (op, args) {
        let mut scope = relations.clone();

        for binding in bindings.list()? {
            let [name, _] = binding.list()? else {
                bail!("Invalid quantified binding")
            };

            scope.remove(name.atom()?);
        }

        ensure!(
            !has_relation(body, &scope)?,
            "Quantified relational premise"
        );

        return Ok(false);
    }

    let mut relational = false;

    for arg in args {
        relational |= has_relation(arg, relations)?;
    }

    ensure!(
        !relational || op == "and",
        "Relational premise under unsupported operator {op}"
    );

    Ok(relational || relations.contains(op))
}
