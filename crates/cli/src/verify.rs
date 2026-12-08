use anyhow::{Context, Result, bail, ensure};
use inductir_agent::Agent;
use inductir_protocol::{SCHEMA_VERSION, VerificationStatus, VerificationTask};
use inductir_seahorn::{Export, SeaHorn};
use inductir_verifier::{Problem, Solver, digest};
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

    let (id, loaded) = load(input, raw, sea, agent.is_some(), solver.remaining())
        .await
        .with_context(|| format!("Cannot load verification input {}", input.display()))?;

    match agent {
        Some(agent) => {
            tracing::info!("Requesting lemmas from the model");

            let (problem, llvm_ir) = loaded.into_problem(&id)?;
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
            .baseline(loaded.source(), qgen)
            .await
            .map(|(status, _)| status),
    }
}

enum Input {
    Smtlib(String),
    Bitcode(Export),
}

impl Input {
    fn source(&self) -> &str {
        match self {
            Self::Smtlib(source) => source,
            Self::Bitcode(export) => &export.smtlib,
        }
    }

    fn into_problem(self, id: &str) -> Result<(Problem, Option<String>)> {
        match self {
            Self::Smtlib(source) => Ok((Problem::parse(id, source)?, None)),
            Self::Bitcode(mut export) => {
                let llvm_ir = export.llvm_ir.take();
                Ok((Problem::from_seahorn(id, export)?.0, llvm_ir))
            }
        }
    }
}

async fn load(
    input: &Path,
    raw: bool,
    sea: &SeaHorn,
    include_llvm_ir: bool,
    timeout: Duration,
) -> Result<(String, Input)> {
    let metadata = fs::metadata(input)
        .await
        .with_context(|| format!("Cannot open {}", input.display()))?;

    if metadata.is_dir() {
        ensure!(
            !raw,
            "SeaHorn frontend options (--raw, --entry, --null-check, --bounds-check) require a .bc file"
        );
        tracing::debug!("Loading prepared task");
        return load_prepared(input).await;
    }

    ensure!(metadata.is_file(), "Expected an input file");

    let id = input
        .file_stem()
        .and_then(|stem| stem.to_str())
        .context("Expected a UTF-8 input name")?;

    let export = match input.extension().and_then(|ext| ext.to_str()) {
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
            return Ok((id.into(), Input::Smtlib(fs::read_to_string(input).await?)));
        }
        _ if raw => {
            bail!(
                "SeaHorn frontend options (--raw, --entry, --null-check, --bounds-check) require a .bc file"
            )
        }
        _ => bail!("Expected .bc or fixedpoint .smt2"),
    };

    for line in export.log.lines() {
        if line.starts_with("-- Inserted ") && line.contains("null dereference checks") {
            tracing::info!("{line}");
        } else if line.starts_with("WARNING:") {
            tracing::debug!("{line}");
        }
    }

    Ok((id.into(), Input::Bitcode(export)))
}

async fn load_prepared(dir: &Path) -> Result<(String, Input)> {
    let task: VerificationTask = serde_json::from_slice(&fs::read(dir.join("task.json")).await?)?;

    ensure!(
        task.schema_version == SCHEMA_VERSION,
        "Unsupported task schema"
    );

    let source = fs::read_to_string(dir.join("original.smt2")).await?;

    ensure!(
        task.chc_digest == digest(source.as_bytes()),
        "Original CHC digest mismatch"
    );

    Ok((task.task_id, Input::Smtlib(source)))
}
