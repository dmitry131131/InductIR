use crate::verify;
use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use inductir_agent::Agent;
use inductir_config::Config;
use inductir_seahorn::SeaHorn;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "inductir", about = "Verify fixedpoint CHC or LLVM bitcode")]
pub struct Cli {
    #[command(subcommand)]
    command: Action,
    #[arg(long, global = true, default_value = "sea")]
    sea: PathBuf,
    #[arg(long, global = true, default_value_t = 10000, value_parser = clap::value_parser!(u32).range(1..))]
    timeout_ms: u32,
    #[arg(long, global = true, default_value_t = 100000000)]
    rlimit: u32,
}

#[derive(Subcommand)]
enum Action {
    /// Verify a fixedpoint SMT-LIB file, LLVM bitcode, or a previously prepared task.
    Verify {
        #[arg(long, value_enum, default_value_t = Mode::Baseline)]
        mode: Mode,
        /// TOML configuration file for hybrid mode.
        #[arg(long, default_value = "inductir.toml")]
        config: PathBuf,
        /// Enable the Quic3 quantifier-generation configuration.
        #[arg(long)]
        qgen: bool,
        /// Run the SeaHorn frontend on raw LLVM bitcode before Horn export.
        #[arg(long)]
        raw: bool,
        input: PathBuf,
    },
}

#[derive(Clone, ValueEnum)]
enum Mode {
    /// Run Spacer on the original CHC.
    Baseline,
    /// Ask the model for lemmas and verify them before running Spacer.
    Hybrid,
}

impl Cli {
    pub async fn run(self) -> Result<()> {
        let Action::Verify {
            mode,
            config,
            qgen,
            raw,
            input,
        } = self.command;

        let agent = match mode {
            Mode::Baseline => None,
            Mode::Hybrid => Some(Agent::new(Config::load(&config)?.agent)?),
        };

        let sea = SeaHorn::new(self.sea);
        let timeout = Duration::from_millis(self.timeout_ms.into());

        let status = verify::run(
            &input,
            raw,
            &sea,
            agent.as_ref(),
            qgen,
            timeout,
            self.rlimit,
        )
        .await?;

        writeln!(io::stdout().lock(), "{status}")?;

        Ok(())
    }
}
