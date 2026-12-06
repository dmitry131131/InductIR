use crate::output::{Limits, Report, VerificationResult};
use crate::{baseline, output, prepared};
use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use inductir_protocol::{Decision, VerificationStatus};
use inductir_verifier::{SeaHorn, Solver};
use std::path::PathBuf;
use std::time::Duration;
use tokio::fs::File;

#[derive(Parser)]
#[command(
    name = "inductir",
    about = "Verify fixedpoint CHC with Spacer or a saved interpretation"
)]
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
    /// Export prepared LLVM bitcode or import an original SMT-LIB fixedpoint task.
    Prepare {
        input: PathBuf,
        /// Run the SeaHorn frontend and retain the original bitcode for concrete replay.
        #[arg(long)]
        raw: bool,
        #[arg(long)]
        out: PathBuf,
    },
    /// Run Spacer on the original CHC.
    Verify {
        #[arg(long, value_enum, default_value_t = Mode::Baseline)]
        mode: Mode,
        /// Enable the Quic3 quantifier-generation configuration.
        #[arg(long)]
        qgen: bool,
        /// Override the SeaHorn witness and return this i32 from every nd_int() call.
        #[arg(long, allow_negative_numbers = true)]
        input: Option<i32>,
        task: PathBuf,
    },
    /// Check a saved JSON interpretation against every clause and the query.
    CheckCandidate { task: PathBuf, candidate: PathBuf },
}

#[derive(Clone, ValueEnum)]
enum Mode {
    Baseline,
}

impl Cli {
    pub async fn run(self) -> Result<()> {
        let timeout = Duration::from_millis(self.timeout_ms.into());

        let sea = SeaHorn::new(self.sea);
        let solver = Solver::new(timeout, self.rlimit);

        let result = match self.command {
            Action::Prepare { input, out, raw } => {
                return prepared::prepare(&input, &out, &sea, raw, timeout).await;
            }
            Action::Verify {
                mode: Mode::Baseline,
                qgen,
                input,
                task,
            } => baseline::verify(&solver, &task, qgen, input, &sea).await?,
            Action::CheckCandidate { task, candidate } => {
                let (problem, metadata) = prepared::load(&task).await?;

                let file = File::open(&candidate)
                    .await
                    .with_context(|| candidate.display().to_string())?;

                let candidate = inductir_agent::read_candidate(file).await?;
                let feedback = solver.check(&problem, &candidate).await?;

                let status = match feedback.decision {
                    Decision::Accepted => VerificationStatus::Safe,
                    Decision::Rejected | Decision::Inconclusive => VerificationStatus::Unknown,
                };

                VerificationResult::CheckCandidate {
                    status,
                    chc_digest: metadata.chc_digest,
                    feedback,
                }
            }
        };

        output::print(&Report {
            limits: Limits {
                timeout_ms: self.timeout_ms,
                rlimit: self.rlimit,
            },
            result,
        })
        .await
    }
}
