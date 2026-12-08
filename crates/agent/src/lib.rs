#![doc = include_str!("../README.md")]

mod agent;
mod check_lemmas;
mod context_page;
mod get_ir;
mod get_smt;
mod model;
mod run_solver;

pub use agent::Agent;
pub use inductir_config::{AgentConfig, Provider};
