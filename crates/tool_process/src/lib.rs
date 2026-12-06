#![doc = include_str!("../README.md")]

mod process;

pub use process::{MAX_OUTPUT_BYTES, Output, run};
