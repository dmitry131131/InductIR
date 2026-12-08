#![doc = include_str!("../README.md")]

mod pass_manager;
mod struct_field_null;

pub use pass_manager::{Pass, PassManager};
