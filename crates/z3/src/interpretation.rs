use crate::fixedpoint::{Program, vector};
use crate::horn::{Rules, body, declaration};
use crate::queries::{Target, targets};
use crate::{Answer, QueryRun, Z3, native};
use anyhow::{Context as _, Result, bail, ensure};
use inductir_protocol::Interpretation;
use std::collections::{HashMap, HashSet};
use std::ffi::CString;
use std::ptr;
use std::sync::Arc;
use std::time::Duration;
use z3::ast::{Ast, Bool, Dynamic, forall_const};
use z3::{AstKind, SatResult, Solver};
use z3_sys::*;

struct Definition {
    relation: Dynamic,
    value: Bool,
    quantified: bool,
}

// The native term parser takes an assertion command stream. Prevent the model's
// text from closing our assertion. All token, scope and sort validation is Z3's.
fn ensure_enclosed(expression: &str) -> Result<()> {
    let mut depth = 0usize;
    let mut delimiter = None;

    let mut bytes = expression.bytes().peekable();

    while let Some(byte) = bytes.next() {
        if let Some(end) = delimiter {
            if byte == end {
                delimiter = None;
            } else if end == b'\n' && byte == b'\r' {
                ensure!(
                    bytes.peek() == Some(&b'\n'),
                    "Ambiguous lemma comment ending"
                );
            } else if byte == b'\\' && end != b'\n' {
                bail!("Backslash in quoted lemma text");
            }

            continue;
        }

        match byte {
            b'"' | b'|' => delimiter = Some(byte),
            b';' => delimiter = Some(b'\n'),
            b'(' => depth += 1,
            b')' => {
                depth = depth
                    .checked_sub(1)
                    .context("Unmatched lemma parenthesis")?
            }
            _ => {}
        }
    }

    ensure!(
        depth == 0 && matches!(delimiter, None | Some(b'\n')),
        "Unclosed lemma expression"
    );
    Ok(())
}

impl Definition {
    fn parse(relation: Dynamic, expression: &str) -> Result<Self> {
        ensure_enclosed(expression)?;
        let ctx = relation.get_ctx();
        let c = ctx.get_z3_context();
        let script = CString::new(format!("(assert {expression}\n)"))?;

        let params: Vec<_> = relation
            .children()
            .iter()
            .enumerate()
            .map(|(i, arg)| Dynamic::new_const(format!("arg{i}"), &arg.get_sort()))
            .collect();

        let decls: Vec<_> = params.iter().map(declaration).collect();

        let names: Vec<_> = decls
            .iter()
            .map(|d| unsafe { Z3_get_decl_name(c, *d).unwrap() })
            .collect();

        let assertions = vector(ctx, unsafe {
            Z3_parse_smtlib2_string(
                c,
                script.as_ptr(),
                0,
                ptr::null(),
                ptr::null(),
                decls.len() as u32,
                names.as_ptr(),
                decls.as_ptr(),
            )
        })?;

        ensure!(assertions.len() == 1, "Expected one lemma expression");
        let term = &assertions[0];
        let value = term.as_bool().context("Expected a Boolean lemma")?;
        let quantified = has_quantifier(term, &mut HashMap::new());

        // substitute_funs uses bound index 0 for argument 0. Abstract the
        // parameters in reverse order so nested quantifiers keep their scope.
        let value = if params.is_empty() {
            value
        } else {
            let bounds: Vec<_> = params.iter().rev().map(|p| p as &dyn Ast).collect();
            let abstraction = forall_const(&bounds, &[], &value);
            body(&Dynamic::from_ast(&abstraction)).as_bool().unwrap()
        };

        Ok(Self {
            relation,
            value,
            quantified,
        })
    }
}

fn has_quantifier(term: &Dynamic, seen: &mut HashMap<Dynamic, bool>) -> bool {
    if let Some(value) = seen.get(term) {
        return *value;
    }

    let result = term.kind() == AstKind::Quantifier
        || (term.kind() == AstKind::App
            && term.children().iter().any(|arg| has_quantifier(arg, seen)));

    seen.insert(term.clone(), result);
    result
}

fn valid(rule: &Dynamic, predicates: &[Z3_func_decl], values: &[Z3_ast]) -> Result<bool> {
    let ctx = rule.get_ctx();

    let instantiated = unsafe {
        let term = Z3_substitute_funs(
            ctx.get_z3_context(),
            rule.get_z3_ast(),
            predicates.len() as u32,
            predicates.as_ptr(),
            values.as_ptr(),
        )
        .context("Cannot instantiate Horn rule")?;
        Bool::wrap(ctx, term)
    };

    let solver = Solver::new();
    solver.assert(instantiated.not());

    match solver.check() {
        SatResult::Unsat => Ok(true),
        SatResult::Sat => Ok(false),
        SatResult::Unknown => bail!(
            "Inconclusive induction check: {:?}",
            solver.get_reason_unknown()
        ),
    }
}

struct Batch {
    program: Program,
    queries: Vec<Target>,
    rules: Rules,
    definitions: Vec<Definition>,
}

impl Batch {
    fn load(source: &str, lemmas: &[Interpretation]) -> Result<Self> {
        let mut extended = source.to_owned();
        let mut names = HashSet::new();

        // Asking Z3 for these relations exposes their typed signatures, including
        // declared relations that do not occur in any original rule.
        for lemma in lemmas {
            let id = &lemma.predicate_id;
            let name = id
                .strip_prefix('|')
                .and_then(|s| s.strip_suffix('|'))
                .unwrap_or(id);
            ensure!(
                !name.is_empty()
                    && !name.contains(['|', '\\'])
                    && !name.chars().any(char::is_control),
                "Invalid predicate name {id}"
            );
            ensure!(names.insert(name), "Duplicate interpretation for {id}");
            extended.push_str(&format!("\n(query |{name}|)"));
        }

        let (program, queries) = Program::parse(&extended)?;
        ensure!(
            queries.len() > lemmas.len(),
            "Expected an original fixedpoint query"
        );
        let (original, candidates) = queries.split_at(queries.len() - lemmas.len());
        let queries = targets(&program, original)?;
        // Safety certificates must also discharge the rules defining split targets.
        let rules = Rules::read(&program, original)?;

        let definitions = candidates
            .iter()
            .zip(lemmas)
            .map(|(relation, lemma)| {
                Definition::parse(relation.clone(), &lemma.expression)
                    .with_context(|| format!("Invalid lemma for {}", lemma.predicate_id))
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(Self {
            program,
            queries,
            rules,
            definitions,
        })
    }

    fn check(&self, exclude: Option<&Dynamic>) -> Result<()> {
        let target = exclude.map(declaration);
        let empty = Bool::from_bool(false);

        let mut predicates: Vec<_> = self
            .definitions
            .iter()
            .map(|d| declaration(&d.relation))
            .collect();
        let mut values: Vec<_> = self
            .definitions
            .iter()
            .map(|d| d.value.get_z3_ast())
            .collect();

        // For a safety certificate, interpret the query as empty. Shrinking a
        // positive premise preserves the induction checks on the other heads.
        if let Some(target) = target {
            if let Some(i) = predicates.iter().position(|d| *d == target) {
                values[i] = empty.get_z3_ast();
            } else {
                predicates.push(target);
                values.push(empty.get_z3_ast());
            }
        }

        for (i, rule) in self.rules.clauses.iter().enumerate() {
            let head = declaration(&rule.head);
            let required = if let Some(target) = target {
                head == target
            } else {
                predicates.contains(&head)
            };

            if required {
                ensure!(
                    valid(&rule.formula, &predicates, &values).with_context(|| format!(
                        "Checking rule-{}: {}",
                        i + 1,
                        rule.formula
                    ))?,
                    "The proposed lemmas do not hold for rule-{}: {}",
                    i + 1,
                    rule.formula
                );
            }
        }

        Ok(())
    }

    fn solve(
        &self,
        run: &QueryRun,
        qgen: bool,
        budget: crate::budget::Budget,
    ) -> Result<Answer<()>> {
        self.program.configure(qgen, true)?;

        for definition in &self.definitions {
            if !definition.quantified {
                self.program
                    .add_cover(declaration(&definition.relation), &definition.value)?;
            }
        }

        run.check_pending(&self.queries, budget, |query, timeout| {
            if self.check(Some(query)).is_ok() {
                return Ok(Answer::Unsat);
            }

            self.program.set_timeout(timeout)?;
            self.program.query(query)
        })
    }
}

impl Z3 {
    pub async fn check_lemmas(&self, source: &str, lemmas: &[Interpretation]) -> Result<()> {
        let source = source.to_owned();
        let lemmas = lemmas.to_vec();

        native::run(self.budget, move || {
            Batch::load(&source, &lemmas)?.check(None)
        })
        .await?
        .context("Wall-clock budget exhausted")
    }

    pub async fn query_with_lemmas(
        &self,
        source: &str,
        lemmas: &[Interpretation],
        qgen: bool,
    ) -> Result<Answer<()>> {
        let run = Arc::new(QueryRun::new(source)?);
        self.query_pending(run, lemmas, qgen, self.remaining())
            .await
    }

    pub async fn query_pending(
        &self,
        run: Arc<QueryRun>,
        lemmas: &[Interpretation],
        qgen: bool,
        limit: impl Into<Option<Duration>>,
    ) -> Result<Answer<()>> {
        let budget = self.budget.limited(limit);
        let lemmas = lemmas.to_vec();

        let answer = native::run(budget, move || {
            if lemmas.is_empty() {
                let (program, original) = Program::parse(&run.source)?;
                let queries = targets(&program, &original)?;
                program.configure(qgen, false)?;

                return run.check_pending(&queries, budget, |query, timeout| {
                    program.set_timeout(timeout)?;
                    program.query(query)
                });
            }

            let batch = Batch::load(&run.source, &lemmas)?;
            batch.check(None)?;
            batch.solve(&run, qgen, budget)
        })
        .await?;

        Ok(answer.unwrap_or_else(|| Answer::Unknown("Wall-clock budget exhausted".into())))
    }
}
