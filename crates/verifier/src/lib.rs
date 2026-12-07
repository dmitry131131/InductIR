#![doc = include_str!("../README.md")]

mod chc;
mod solver;

pub use chc::{Problem, digest};
pub use solver::{Solver, SolverAnswer};
