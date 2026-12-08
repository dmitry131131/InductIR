#![doc = include_str!("../README.md")]

mod checks;
mod entry;
mod export;
mod ir;

pub use checks::Checks;
pub use export::{Export, SeaHorn};
pub use ir::function_definitions;
