use anyhow::{Context, Result, bail, ensure};
use clap::ValueEnum;
use inductir_protocol::{SCHEMA_VERSION, VerificationStatus, VerificationTask};
use inductir_seahorn::SeaHorn;
use inductir_verifier::{Problem, Solver};
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::fs;

#[derive(Clone, ValueEnum)]
pub enum Mode {
    /// Run Spacer on the original CHC.
    Baseline,
    /// Use the lemma verification path with the current empty stub.
    Hybrid,
}

pub async fn run(
    input: &Path,
    raw: bool,
    sea: &SeaHorn,
    mode: Mode,
    qgen: bool,
    timeout: Duration,
    rlimit: u32,
) -> Result<VerificationStatus> {
    let start = Instant::now();
    let remaining = || timeout.saturating_sub(start.elapsed());
    let problem = load(input, raw, sea, remaining()).await?;
    let solver = Solver::new(remaining(), rlimit);

    match mode {
        Mode::Baseline => solver
            .baseline(&problem, qgen)
            .await
            .map(|(status, _)| status),
        Mode::Hybrid => {
            let lemmas = inductir_agent::propose();
            solver.hybrid(&problem, &lemmas, qgen).await
        }
    }
}

async fn load(input: &Path, raw: bool, sea: &SeaHorn, timeout: Duration) -> Result<Problem> {
    let metadata = fs::metadata(input)
        .await
        .with_context(|| format!("Cannot open {}", input.display()))?;

    if metadata.is_dir() {
        ensure!(!raw, "--raw requires an LLVM bitcode file");
        return load_prepared(input).await;
    }

    ensure!(metadata.is_file(), "Expected an input file");

    let id = input
        .file_stem()
        .and_then(|stem| stem.to_str())
        .context("Expected a UTF-8 input name")?;

    let export = match input.extension().and_then(|ext| ext.to_str()) {
        Some("bc") if raw => sea.export_raw_bitcode(input, timeout).await?,
        Some("bc") => sea.export_bitcode(input, timeout).await?,
        Some("smt2") if !raw => return Problem::parse(id, fs::read_to_string(input).await?),
        _ => bail!("Expected .bc for --raw, otherwise .bc or fixedpoint .smt2"),
    };

    let (problem, _) = Problem::from_seahorn(id, export)?;
    Ok(problem)
}

async fn load_prepared(dir: &Path) -> Result<Problem> {
    let task: VerificationTask = serde_json::from_slice(&fs::read(dir.join("task.json")).await?)?;

    ensure!(
        task.schema_version == SCHEMA_VERSION,
        "Unsupported task schema"
    );

    let source = fs::read_to_string(dir.join("original.smt2")).await?;
    let problem = Problem::parse(&task.task_id, source)?;

    ensure!(
        task.chc_digest == problem.task().chc_digest,
        "Original CHC digest mismatch"
    );

    Ok(problem)
}
