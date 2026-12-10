use crate::verify;
use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use inductir_agent::Agent;
use inductir_config::Config;
use inductir_seahorn::{Checks, SeaHorn};
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "inductir", about = "Verify fixedpoint CHC or LLVM bitcode")]
pub struct Cli {
    #[command(subcommand)]
    command: Action,
    /// Set the diagnostic log level (error, warn, info, debug, trace).
    #[arg(short = 'l', long, global = true, default_value = "warn")]
    pub(crate) log_level: tracing::Level,
    #[arg(long, global = true, default_value = "sea")]
    sea: PathBuf,
    /// Wall-clock budget for the entire verification in milliseconds. Omit for no deadline.
    #[arg(long, global = true, value_parser = clap::value_parser!(u32).range(1..))]
    timeout_ms: Option<u32>,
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
        /// Select a defined function in a raw bitcode module without main. Implies --raw.
        #[arg(long, value_name = "FUNCTION", value_parser = clap::builder::NonEmptyStringValueParser::new())]
        entry: Option<String>,
        #[command(flatten)]
        checks: Checks,
        input: PathBuf,
    },
}

#[derive(Clone, Debug, ValueEnum)]
enum Mode {
    /// Run Spacer on the original CHC.
    Baseline,
    /// Let the model revise lemmas using feedback from the solver.
    Hybrid,
}

impl Cli {
    pub async fn run(self) -> Result<()> {
        let Action::Verify {
            mode,
            config,
            qgen,
            raw,
            entry,
            checks,
            input,
        } = self.command;

        let raw = raw || entry.is_some() || checks.any_enabled();
        tracing::info!(input = %input.display(), ?mode, "Starting verification");
        tracing::debug!(
            timeout_ms = self.timeout_ms,
            rlimit = self.rlimit,
            qgen,
            raw,
            ?entry,
            ?checks,
            "Verification settings"
        );

        let agent = match mode {
            Mode::Baseline => None,
            Mode::Hybrid => {
                tracing::debug!(path = %config.display(), "Loading agent configuration");
                Some(Agent::new(Config::load(&config)?.agent)?)
            }
        };

        let sea = SeaHorn::new(self.sea).with_frontend(entry, checks);
        let timeout = self.timeout_ms.map(|ms| Duration::from_millis(ms.into()));

        let (status, (proved, total)) = verify::run(
            &input,
            raw,
            &sea,
            agent.as_ref(),
            qgen,
            timeout,
            self.rlimit,
        )
        .await?;

        tracing::info!(%status, "Verification finished");
        writeln!(io::stderr().lock(), "Proved queries: {proved}/{total}")?;
        writeln!(io::stdout().lock(), "{status}")?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verification_deadline_is_opt_in() {
        let cli = Cli::try_parse_from(["inductir", "verify", "input.bc"]).unwrap();
        assert_eq!(cli.timeout_ms, None);

        let cli = Cli::try_parse_from(["inductir", "verify", "--timeout-ms", "600000", "input.bc"])
            .unwrap();

        assert_eq!(cli.timeout_ms, Some(600_000));
    }
}
