#![doc = include_str!("../README.md")]

mod candidate;
mod status;
mod task;

pub use candidate::Interpretation;
pub use status::VerificationStatus;
pub use task::{CheckKind, Clause, SCHEMA_VERSION, VerificationTask};
