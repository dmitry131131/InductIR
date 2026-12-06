use super::harness::{Inputs, scalar_module};
use crate::{SeaHorn, digest};
use anyhow::{Context, Result, bail, ensure};
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::fs;
use tokio::process::Command;
use tokio::task::spawn_blocking;

pub struct ConcreteReplay<'a> {
    raw: &'a Path,
    expected_digest: &'a str,
}

impl<'a> ConcreteReplay<'a> {
    pub fn new(raw: &'a Path, expected_digest: &'a str) -> Self {
        Self {
            raw,
            expected_digest,
        }
    }

    pub async fn with_input(&self, input: i32, budget: Duration) -> Result<bool> {
        Ok(self
            .confirm(budget, async |_, _, _| Ok(Inputs::Repeated(input)))
            .await?
            .0)
    }

    pub async fn with_witness(&self, sea: &SeaHorn, budget: Duration) -> Result<(bool, Vec<i32>)> {
        self.confirm(budget, async |snapshot, dir, remaining| {
            let values = sea
                .tool
                .witness_inputs(snapshot, &dir.join("witness.ll"), remaining)
                .await?;

            Ok(Inputs::Witness(values))
        })
        .await
    }

    async fn confirm(
        &self,
        budget: Duration,
        select: impl AsyncFnOnce(&Path, &Path, Duration) -> Result<Inputs>,
    ) -> Result<(bool, Vec<i32>)> {
        let start = Instant::now();
        let remaining = || budget.saturating_sub(start.elapsed());

        let bytes = fs::read(self.raw)
            .await
            .context("Original bitcode unavailable")?;

        ensure!(
            digest(&bytes) == self.expected_digest,
            "Original bitcode digest mismatch"
        );

        let dir = spawn_blocking(tempfile::tempdir).await??;
        let snapshot = dir.path().join("original.bc");
        fs::write(&snapshot, bytes).await?;
        let mut opt = Command::new("opt");

        ensure!(!remaining().is_zero(), "Concrete replay timed out");

        opt.args(["-S", "-strip-debug", "-mem2reg"])
            .arg(&snapshot)
            .args(["-o", "-"]);

        let promoted = inductir_tool_process::run(&mut opt, remaining())
            .await?
            .context("Concrete replay timed out")?;

        ensure!(
            promoted.success,
            "LLVM could not prepare concrete replay: {}",
            promoted.stderr
        );

        let inputs = select(&snapshot, dir.path(), remaining()).await?;
        let module = scalar_module(&promoted.stdout, &inputs)?;
        let replay = dir.path().join("replay.ll");
        fs::write(&replay, module).await?;
        let mut lli = Command::new("lli");
        lli.arg("--force-interpreter").arg(replay);

        ensure!(!remaining().is_zero(), "Concrete replay timed out");
        let result = inductir_tool_process::run(&mut lli, remaining())
            .await?
            .context("Concrete replay timed out")?;

        ensure!(
            result.success,
            "Concrete execution failed: {}",
            result.stderr
        );

        let reached_error = match result.stdout.as_str() {
            "inductir-error\n" => true,
            "" => false,
            _ => bail!("Unexpected output from concrete execution"),
        };

        let values = match inputs {
            Inputs::Repeated(input) => vec![input],
            Inputs::Witness(values) => values,
        };

        Ok((reached_error, values))
    }
}

pub async fn confirm_input(
    raw: &Path,
    expected_digest: &str,
    input: i32,
    budget: Duration,
) -> Result<bool> {
    ConcreteReplay::new(raw, expected_digest)
        .with_input(input, budget)
        .await
}

pub async fn confirm_spacer_inputs(
    raw: &Path,
    expected_digest: &str,
    sea: &Path,
    budget: Duration,
) -> Result<(bool, Vec<i32>)> {
    ConcreteReplay::new(raw, expected_digest)
        .with_witness(&SeaHorn::new(sea), budget)
        .await
}
