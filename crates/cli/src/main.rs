#![doc = include_str!("../README.md")]

mod commands;
mod verify;

use clap::Parser;
use std::io;
use std::process::ExitCode;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::prelude::*;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let cli = commands::Cli::parse();

    tracing_subscriber::registry()
        .with(Targets::new().with_target("inductir", cli.log_level))
        .with(tracing_subscriber::fmt::layer().with_writer(io::stderr))
        .init();

    if let Err(error) = cli.run().await {
        tracing::error!("{error:#}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
