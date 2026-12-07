#![doc = include_str!("../README.md")]

mod commands;
mod verify;

use clap::Parser;
use std::process::ExitCode;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    if let Err(error) = commands::Cli::parse().run().await {
        eprintln!("{error:#}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
