#![doc = include_str!("../README.md")]

mod candidate;
mod status;
mod task;

pub use candidate::{CandidateSet, CheckFeedback, Decision, Interpretation, Obligation};
pub use status::VerificationStatus;
pub use task::{CheckKind, Clause, SCHEMA_VERSION, VerificationTask};
