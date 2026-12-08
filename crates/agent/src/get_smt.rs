use crate::context_page::{Cursor, page, preview};
use inductir_verifier::Problem;
use rig_agent::tool::{Tool, ToolContext};
use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use std::collections::{HashMap, HashSet, VecDeque};
use std::convert::Infallible;
use std::fmt::Write as _;
use std::sync::Arc;

#[derive(Default, Deserialize, JsonSchema)]
pub(crate) struct SmtRequest {
    /// Fetch all rules defining these predicates. Omit to follow the query's dependencies.
    #[serde(default)]
    predicates: Vec<String>,
    /// Fetch a particular rule using the ID from a previous response.
    rule_id: Option<String>,
    #[serde(default)]
    cursor: Cursor,
}

pub(crate) struct GetSmt {
    problem: Arc<Problem>,
    definitions: HashMap<String, Vec<usize>>,
    query_rules: Vec<usize>,
    predicates: Vec<String>,
}

impl GetSmt {
    pub fn new(problem: Arc<Problem>) -> Self {
        let task = problem.task();
        let mut definitions: HashMap<String, Vec<usize>> = HashMap::new();

        for (index, clause) in task.clauses.iter().enumerate() {
            definitions
                .entry(clause.head.clone())
                .or_default()
                .push(index);
        }

        let mut pending = task
            .queries
            .iter()
            .map(String::as_str)
            .collect::<VecDeque<_>>();
        let mut seen = pending.iter().copied().collect::<HashSet<_>>();
        let mut query_rules = Vec::new();
        let mut predicates = Vec::new();

        while let Some(name) = pending.pop_front() {
            predicates.push(name.to_owned());

            for &index in definitions.get(name).into_iter().flatten() {
                query_rules.push(index);

                for premise in &task.clauses[index].premises {
                    if seen.insert(premise) {
                        pending.push_back(premise);
                    }
                }
            }
        }

        Self {
            problem,
            definitions,
            query_rules,
            predicates,
        }
    }

    pub fn predicates(&self) -> impl Iterator<Item = &str> {
        self.predicates.iter().map(String::as_str)
    }

    pub fn summary(&self) -> String {
        format!(
            "Goal: {}.\nSMT: {} rules in the query dependency graph. Predicates: {}.",
            self.problem.task().property,
            self.query_rules.len(),
            preview(self.predicates())
        )
    }

    fn render(&self, indices: &[usize], cursor: Cursor) -> String {
        let task = self.problem.task();

        // Assign signatures to their first rule before paging so continuation offsets stay stable.
        let rules = indices.iter().scan(HashSet::new(), |seen, &index| {
            let clause = &task.clauses[index];

            let signatures: Vec<_> = std::iter::once(&clause.head)
                .chain(&clause.premises)
                .filter(|name| seen.insert(name.as_str()))
                .collect();

            Some((clause, signatures))
        });

        let items = rules.map(|(clause, signatures)| {
            let mut text = String::new();

            for name in signatures {
                let sorts = task.predicates[name].join(", ");
                let count = self.definitions.get(name).map_or(0, Vec::len);
                writeln!(text, "{name}({sorts}) rules={count}").expect("writing to a String");
            }

            write!(text, "{} {}", clause.id, clause.expression).expect("writing to a String");
            text
        });

        page(items, cursor)
    }

    fn read(&self, request: SmtRequest) -> String {
        let mut selected = Vec::new();

        let indices = if let Some(id) = request.rule_id {
            if !request.predicates.is_empty() {
                return "Choose either rule_id or predicates.".into();
            }

            let Some(index) = self
                .problem
                .task()
                .clauses
                .iter()
                .position(|clause| clause.id == id)
            else {
                return "Unknown rule ID. Use get_smt without selectors to start from the query."
                    .into();
            };

            selected.push(index);
            &selected
        } else if request.predicates.is_empty() {
            &self.query_rules
        } else {
            let mut seen = HashSet::new();

            for name in request.predicates {
                if !self.problem.task().predicates.contains_key(&name) {
                    return format!(
                        "Unknown predicate {name:?}. Use names from the SMT overview or rule signatures."
                    );
                }

                if seen.insert(name.clone())
                    && let Some(rules) = self.definitions.get(&name)
                {
                    selected.extend_from_slice(rules);
                }
            }

            &selected
        };

        if indices.is_empty() {
            return "The selected predicates have no defining rules.".into();
        }

        self.render(indices, request.cursor)
    }
}

impl Tool for GetSmt {
    const NAME: &'static str = "get_smt";
    type Args = SmtRequest;
    type Output = String;
    type Error = Infallible;

    fn description(&self) -> String {
        "Read Horn rules and typed signatures. Call with {} for rules leading to the query, closest first. Batch predicate names to read their definitions, or read a known rule_id. Continue a partial selection with its cursor.".into()
    }

    fn parameters(&self) -> serde_json::Value {
        schema_for!(SmtRequest).into()
    }

    async fn call(&self, _: &mut ToolContext, request: SmtRequest) -> Result<String, Infallible> {
        Ok(self.read(request))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traverses_all_premises_once_and_omits_disconnected_rules() {
        let source =
            "(declare-rel done ()) (declare-rel a ()) (declare-rel b ()) (declare-rel unused ())
                      (rule unused) (rule a) (rule (=> a b)) (rule (=> b a))
                      (rule (=> (and a b) done)) (rule (=> a done)) (query done)";

        let problem = Problem::parse("graph", source.into()).unwrap();
        let tool = GetSmt::new(Arc::new(problem));
        let result = tool.read(SmtRequest::default());

        assert!(!result.lines().any(|line| line.starts_with(';')));
        assert_eq!(result.matches("done() rules=2").count(), 1);
        assert!(result.contains("rule-5 "));
        assert!(result.contains("rule-6 "));
        assert!(!result.contains("unused"));
        assert_eq!(
            result
                .lines()
                .filter(|line| line.starts_with("rule-"))
                .count(),
            5
        );
        assert_eq!(result.matches("a() rules=2").count(), 1);
        assert_eq!(result.matches("b() rules=1").count(), 1);

        let request = SmtRequest {
            predicates: vec!["a".into(), "unused".into(), "a".into()],
            ..Default::default()
        };

        let selected = tool.read(request);
        assert_eq!(
            selected
                .lines()
                .filter(|line| line.starts_with("rule-"))
                .count(),
            3
        );
        assert!(selected.contains("rule-1"));
        assert!(!selected.contains("rule-5"));
    }
}
