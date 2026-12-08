use crate::fixedpoint::Program;
use anyhow::{Context as _, Result, ensure};
use inductir_protocol::{CheckKind, Clause, VerificationTask};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ffi::CStr;
use z3::ast::{Ast, Bool, Dynamic};
use z3::{AstKind, DeclKind, SortKind};
use z3_sys::*;

pub(crate) fn declaration(app: &Dynamic) -> Z3_func_decl {
    let c = app.get_ctx().get_z3_context();
    // Callers have established that this is a function application.
    unsafe { Z3_get_app_decl(c, Z3_to_app(c, app.get_z3_ast()).unwrap()).unwrap() }
}

pub(crate) fn body(quantifier: &Dynamic) -> Dynamic {
    let ctx = quantifier.get_ctx();
    unsafe {
        Dynamic::wrap(
            ctx,
            Z3_get_quantifier_body(ctx.get_z3_context(), quantifier.get_z3_ast()).unwrap(),
        )
    }
}

// The numeric tag for uninterpreted functions varies between libz3 versions.
// Read the C enum as an integer, including tags absent from the bundled Rust bindings.
unsafe extern "C" {
    #[link_name = "Z3_get_decl_kind"]
    fn decl_kind_code(ctx: Z3_context, decl: Z3_func_decl) -> std::ffi::c_uint;
}

pub(crate) fn kind_code(term: &Dynamic) -> Option<u32> {
    (term.kind() == AstKind::App)
        .then(|| unsafe { decl_kind_code(term.get_ctx().get_z3_context(), declaration(term)) })
}

// Only positive relational premises justify the inductive overapproximation.
// Let sharing can make the parsed AST much smaller than its expanded tree.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Occurrence {
    Pure,
    Positive,
    Nested,
}

struct Relations {
    uninterpreted: u32,
    occurrences: HashMap<Dynamic, Occurrence>,
    signatures: BTreeMap<String, Vec<String>>,
}

impl Relations {
    fn new() -> Self {
        let sample = Dynamic::from_ast(&Bool::fresh_const("relation"));
        Self {
            uninterpreted: kind_code(&sample).unwrap(),
            occurrences: HashMap::new(),
            signatures: BTreeMap::new(),
        }
    }

    fn is_relation(&self, term: &Dynamic) -> bool {
        term.sort_kind() == SortKind::Bool && kind_code(term) == Some(self.uninterpreted)
    }

    fn premise_names(&self, premise: Option<Dynamic>) -> Vec<String> {
        let mut names = BTreeSet::new();
        let mut seen = HashSet::new();
        let mut pending: Vec<_> = premise.into_iter().collect();

        while let Some(term) = pending.pop() {
            if self.occurrences.get(&term) != Some(&Occurrence::Positive)
                || !seen.insert(term.clone())
            {
                continue;
            }

            if self.is_relation(&term) {
                names.insert(term.decl().name());
            } else {
                pending.extend(term.children());
            }
        }

        names.into_iter().collect()
    }

    fn classify(&mut self, term: &Dynamic) -> Occurrence {
        if let Some(result) = self.occurrences.get(term) {
            return *result;
        }

        let args = match term.kind() {
            AstKind::Quantifier => vec![body(term)],
            AstKind::App => term.children(),
            _ => return Occurrence::Pure,
        };

        let children: Vec<_> = args.iter().map(|arg| self.classify(arg)).collect();
        let pure_args = children.iter().all(|c| *c == Occurrence::Pure);

        let occurrence = if self.is_relation(term) {
            self.signatures
                .entry(term.decl().name())
                .or_insert_with(|| args.iter().map(|arg| arg.get_sort().to_string()).collect());

            if pure_args {
                Occurrence::Positive
            } else {
                Occurrence::Nested
            }
        } else if pure_args {
            Occurrence::Pure
        } else if kind_code(term) == Some(DeclKind::And as u32)
            && !children.contains(&Occurrence::Nested)
        {
            Occurrence::Positive
        } else {
            Occurrence::Nested
        };

        self.occurrences.insert(term.clone(), occurrence);
        occurrence
    }
}

pub(crate) struct Rule {
    pub formula: Dynamic,
    pub head: Dynamic,
    premise: Option<Dynamic>,
    kind: CheckKind,
}

pub(crate) struct Rules {
    pub clauses: Vec<Rule>,
    declarations: BTreeMap<String, String>,
    relations: Relations,
}

impl Rules {
    pub fn read(program: &Program, queries: &[Dynamic]) -> Result<Self> {
        let mut relations = Relations::new();
        ensure!(
            queries.iter().all(|q| relations.is_relation(q)),
            "Expected a query on a relation"
        );
        let mut clauses = Vec::new();
        let mut declarations = BTreeMap::new();

        for query in queries {
            relations.classify(query);
        }

        for formula in program.rules()? {
            let mut term = formula.clone();

            while term.kind() == AstKind::Quantifier {
                let c = term.get_ctx().get_z3_context();
                let q = term.get_z3_ast();

                unsafe {
                    ensure!(
                        Z3_is_quantifier_forall(c, q),
                        "Expected a universally quantified rule"
                    );

                    for i in 0..Z3_get_quantifier_num_bound(c, q) {
                        let name = Z3_get_quantifier_bound_name(c, q, i).unwrap();
                        let name = match Z3_get_symbol_kind(c, name) {
                            SymbolKind::Int => Z3_get_symbol_int(c, name).to_string(),
                            SymbolKind::String => CStr::from_ptr(Z3_get_symbol_string(c, name))
                                .to_string_lossy()
                                .into_owned(),
                        };

                        let sort = Z3_get_quantifier_bound_sort(c, q, i).unwrap();
                        let sort = CStr::from_ptr(Z3_sort_to_string(c, sort))
                            .to_string_lossy()
                            .into_owned();
                        declarations.insert(name, sort);
                    }
                }

                term = body(&term);
            }

            let mut kind = CheckKind::Initialization;
            let mut relational_premise = None;

            if kind_code(&term) == Some(DeclKind::Implies as u32) {
                let premise = term.nth_child(0).context("Missing Horn premise")?;
                kind = match relations.classify(&premise) {
                    Occurrence::Pure => CheckKind::Initialization,
                    Occurrence::Positive => {
                        relational_premise = Some(premise);
                        CheckKind::Consecution
                    }
                    Occurrence::Nested => {
                        anyhow::bail!("Expected a positive Horn premise, found {premise}")
                    }
                };

                term = term.nth_child(1).context("Missing Horn conclusion")?;
            }

            ensure!(
                relations.is_relation(&term),
                "Expected a relation in the Horn conclusion, found {term}"
            );
            ensure!(
                relations.classify(&term) == Occurrence::Positive,
                "Relation inside Horn conclusion argument"
            );

            if queries.iter().any(|q| declaration(&term) == declaration(q)) {
                kind = CheckKind::Safety;
            }

            clauses.push(Rule {
                formula,
                head: term,
                premise: relational_premise,
                kind,
            });
        }

        Ok(Self {
            clauses,
            declarations,
            relations,
        })
    }
}

pub fn describe(source: &str, task: &mut VerificationTask) -> Result<()> {
    let (program, queries) = Program::parse(source)?;
    ensure!(
        !queries.is_empty(),
        "Expected at least one fixedpoint query"
    );
    let rules = Rules::read(&program, &queries)?;
    task.queries = queries.iter().map(|q| q.decl().name()).collect();
    task.query = task.queries[0].clone();
    task.property = format!("Unreachability of {}", task.queries.join(", "));
    task.declarations = rules.declarations;

    task.clauses = rules
        .clauses
        .into_iter()
        .enumerate()
        .map(|(i, rule)| Clause {
            id: format!("rule-{}", i + 1),
            expression: rule.formula.to_string(),
            kind: rule.kind,
            head: rule.head.decl().name(),
            premises: rules.relations.premise_names(rule.premise),
        })
        .collect();

    task.predicates = rules.relations.signatures;
    Ok(())
}
