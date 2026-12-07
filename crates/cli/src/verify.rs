use anyhow::{Context, Result, bail, ensure};
use inductir_agent::Agent;
use inductir_protocol::{SCHEMA_VERSION, VerificationStatus, VerificationTask};
use inductir_seahorn::SeaHorn;
use inductir_verifier::{Problem, Solver};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::fs;

pub async fn run(
    input: &Path,
    raw: bool,
    sea: &SeaHorn,
    agent: Option<&Agent>,
    qgen: bool,
    timeout: Duration,
    rlimit: u32,
) -> Result<VerificationStatus> {
    let solver = Arc::new(Solver::new(timeout, rlimit));

    let (problem, llvm_ir) = load(input, raw, sea, agent.is_some(), solver.remaining())
        .await
        .with_context(|| format!("Cannot load verification input {}", input.display()))?;

    match agent {
        Some(agent) => {
            tracing::info!("Requesting lemmas from the model");

            let problem = Arc::new(problem);

            let lemmas = agent
                .propose_for_problem(
                    Arc::clone(&problem),
                    llvm_ir.as_deref(),
                    Arc::clone(&solver),
                )
                .await?;

            tracing::info!(count = lemmas.len(), "Received proposed lemmas");
            solver.hybrid(&problem, &lemmas, qgen).await
        }
        None => solver
            .baseline(&problem, qgen)
            .await
            .map(|(status, _)| status),
    }
}

async fn load(
    input: &Path,
    raw: bool,
    sea: &SeaHorn,
    include_llvm_ir: bool,
    timeout: Duration,
) -> Result<(Problem, Option<String>)> {
    let metadata = fs::metadata(input)
        .await
        .with_context(|| format!("Cannot open {}", input.display()))?;

    if metadata.is_dir() {
        ensure!(!raw, "--raw requires an LLVM bitcode file");
        tracing::debug!("Loading prepared task");
        return Ok((load_prepared(input).await?, None));
    }

    ensure!(metadata.is_file(), "Expected an input file");

    let id = input
        .file_stem()
        .and_then(|stem| stem.to_str())
        .context("Expected a UTF-8 input name")?;

    let mut export = match input.extension().and_then(|ext| ext.to_str()) {
        Some("bc") if raw => {
            tracing::info!("Running the SeaHorn frontend and exporting Horn clauses");
            sea.export_raw_bitcode(input, include_llvm_ir, timeout)
                .await?
        }
        Some("bc") => {
            tracing::info!("Exporting Horn clauses with SeaHorn");
            sea.export_bitcode(input, include_llvm_ir, timeout).await?
        }
        Some("smt2") if !raw => {
            tracing::debug!("Loading fixedpoint SMT-LIB");
            return Ok((Problem::parse(id, fs::read_to_string(input).await?)?, None));
        }
        _ => bail!("Expected .bc for --raw, otherwise .bc or fixedpoint .smt2"),
    };

    let llvm_ir = export.llvm_ir.take();
    let (problem, _) = Problem::from_seahorn(id, export)?;
    Ok((problem, llvm_ir))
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
