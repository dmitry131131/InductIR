#![doc = include_str!("../README.md")]

mod agent;
mod check_lemmas;
mod model;

pub use agent::Agent;
pub use inductir_config::{AgentConfig, Provider};
