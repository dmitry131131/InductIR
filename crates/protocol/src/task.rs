use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerificationTask {
    pub schema_version: u32,
    pub task_id: String,
    pub chc_digest: String,
    pub input_digest: String,
    pub entry_point: Option<String>,
    pub property: String,
    pub declarations: BTreeMap<String, String>,
    pub predicates: BTreeMap<String, Vec<String>>,
    pub clauses: Vec<Clause>,
    pub query: String,
    #[serde(default)]
    pub queries: Vec<String>,
    pub export_command: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frontend_command: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additional_frontend_commands: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Clause {
    pub id: String,
    pub expression: String,
    pub kind: CheckKind,
    #[serde(default)]
    pub head: String,
    #[serde(default)]
    pub premises: Vec<String>,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CheckKind {
    Initialization,
    Consecution,
    Safety,
}
