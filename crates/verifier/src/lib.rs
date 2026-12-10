#![doc = include_str!("../README.md")]

mod problem;
mod solver;

pub use inductir_z3::{QueryOutcome, QueryRun};
pub use problem::{Problem, digest};
pub use solver::{Solver, SolverAnswer};
