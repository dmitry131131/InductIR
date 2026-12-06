#![doc = include_str!("../README.md")]

mod baseline;
mod commands;
mod output;
mod prepared;

use clap::Parser;
use std::process::ExitCode;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    if let Err(error) = commands::Cli::parse().run().await {
        let _ = output::print_error(&error).await;
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
