use super::sexpr::Expr;
use anyhow::{Result, bail, ensure};
use std::collections::{BTreeMap, BTreeSet};

pub(super) type Variables = BTreeMap<String, String>;
pub(super) type Predicates = BTreeMap<String, Vec<String>>;

const ARRAY: &str = "(Array Int Int)";

pub(super) fn sort(expr: &Expr) -> Result<String> {
    let name = expr.to_string();

    ensure!(
        matches!(name.as_str(), "Bool" | "Int" | ARRAY),
        "Unsupported sort {name}"
    );

    Ok(name)
}

pub(super) fn symbol(expr: &Expr) -> Result<&str> {
    let name = expr.atom()?;

    if let Some(inner) = name.strip_prefix('|').and_then(|s| s.strip_suffix('|')) {
        // Only accept quotes when they are needed, so each symbol has a unique spelling.

        ensure!(
            inner.contains(['(', ')', ' '])
                && inner.is_ascii()
                && !inner.chars().any(char::is_control),
            "Unsupported quoted identifier {name}"
        );

        return Ok(name);
    }

    ensure!(
        name.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '@' | '_')),
        "Invalid identifier {name}"
    );

    ensure!(
        name.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_@%.$!-".contains(&c)),
        "Invalid identifier {name}"
    );

    ensure!(
        !matches!(
            name,
            "true"
                | "false"
                | "let"
                | "forall"
                | "exists"
                | "as"
                | "_"
                | "Int"
                | "Bool"
                | "Array"
                | "and"
                | "or"
                | "not"
                | "ite"
                | "store"
                | "select"
                | "distinct"
        ) && !name.starts_with("@inductir."),
        "Reserved identifier {name}"
    );

    Ok(name)
}

pub(super) fn infer(expr: &Expr, vars: &Variables, predicates: &Predicates) -> Result<String> {
    let args = match expr {
        Expr::Atom(name) => {
            if let Some(ty) = vars.get(name) {
                return Ok(ty.clone());
            }

            if matches!(name.as_str(), "true" | "false")
                || predicates.get(name).is_some_and(Vec::is_empty)
            {
                return Ok("Bool".into());
            }

            if name.bytes().all(|b| b.is_ascii_digit()) && (name == "0" || !name.starts_with('0')) {
                return Ok("Int".into());
            }

            bail!("Unknown or unapplied symbol {name}");
        }
        Expr::List(args) => args,
    };

    let (head, args) = args
        .split_first()
        .ok_or_else(|| anyhow::anyhow!("Empty expression"))?;

    let op = head.atom()?;

    if matches!(op, "forall" | "let") {
        let [bindings, body] = args else {
            bail!("Invalid {op} expression")
        };

        let mut scope = vars.clone();
        let mut names = BTreeSet::new();
        let bindings = bindings.list()?;
        ensure!(!bindings.is_empty(), "Empty bindings");

        for binding in bindings {
            let [name, value] = binding.list()? else {
                bail!("Invalid binding")
            };

            let name = symbol(name)?;

            ensure!(
                names.insert(name) && !predicates.contains_key(name),
                "Ambiguous binding {name}"
            );

            let ty = if op == "let" {
                infer(value, vars, predicates)?
            } else {
                ensure!(
                    sort(value)? == "Int",
                    "Only integer quantifiers are supported"
                );

                "Int".into()
            };

            scope.insert(name.into(), ty);
        }

        let result = infer(body, &scope, predicates)?;

        ensure!(
            op == "let" || result == "Bool",
            "Expected Boolean quantified body"
        );

        return Ok(result);
    }

    let types = args
        .iter()
        .map(|arg| infer(arg, vars, predicates))
        .collect::<Result<Vec<_>>>()?;

    let all = |s: &str| types.iter().all(|t| t == s);

    let result = match op {
        "and" | "or" | "=>" if types.len() >= 2 && all("Bool") => "Bool",
        "not" if types == ["Bool"] => "Bool",
        "=" | "distinct" if types.len() >= 2 && all(&types[0]) => "Bool",
        "<" | ">" | "<=" | ">=" if types.len() >= 2 && all("Int") => "Bool",
        "+" | "-" if !types.is_empty() && all("Int") => "Int",
        "*" if types == ["Int", "Int"] && args.iter().any(integer_literal) => "Int",
        "select" if types == [ARRAY, "Int"] => "Int",
        "store" if types == [ARRAY, "Int", "Int"] => ARRAY,
        "ite" if types.len() == 3 && types[0] == "Bool" && types[1] == types[2] => &types[1],
        name if predicates.get(name) == Some(&types) && !types.is_empty() => "Bool",
        _ => bail!("Unsupported or ill-typed application of {op} to {types:?}"),
    };

    Ok(result.into())
}

fn integer_literal(expr: &Expr) -> bool {
    match expr {
        Expr::Atom(name) => name.bytes().all(|c| c.is_ascii_digit()),
        Expr::List(parts) => {
            matches!(parts.as_slice(), [op, Expr::Atom(value)] if op.atom().ok() == Some("-") && value.bytes().all(|c| c.is_ascii_digit()))
        }
    }
}
