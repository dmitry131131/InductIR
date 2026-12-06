use crate::CheckKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CandidateSet {
    pub schema_version: u32,
    pub task_id: String,
    pub chc_digest: String,
    pub candidate_id: String,
    pub iteration: u32,
    pub interpretations: Vec<Interpretation>,
    pub explanation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interpretation {
    pub predicate_id: String,
    pub expression: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    Accepted,
    Rejected,
    Inconclusive,
}

#[derive(Debug, Serialize)]
pub struct CheckFeedback {
    pub task_id: String,
    pub candidate_id: String,
    pub decision: Decision,
    pub reason: String,
    pub checked: usize,
    pub failed: Option<Obligation>,
    pub model: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Obligation {
    pub id: String,
    pub kind: CheckKind,
    pub assertion: String,
}
