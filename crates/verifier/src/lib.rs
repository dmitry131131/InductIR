#![doc = include_str!("../README.md")]

mod problem;
mod solver;

pub use problem::{Problem, digest};
pub use solver::{Solver, SolverAnswer};
