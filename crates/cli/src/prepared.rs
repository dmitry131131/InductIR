use crate::output;
use anyhow::{Context, Result, bail, ensure};
use inductir_protocol::{SCHEMA_VERSION, VerificationTask};
use inductir_verifier::{Problem, SeaHorn};
use std::path::Path;
use std::time::Duration;
use tokio::fs;
use tokio::task::spawn_blocking;

pub async fn prepare(
    input: &Path,
    out: &Path,
    sea: &SeaHorn,
    raw: bool,
    timeout: Duration,
) -> Result<()> {
    ensure!(
        !fs::try_exists(out).await?,
        "Output already exists: {}",
        out.display()
    );

    let id = input
        .file_stem()
        .and_then(|s| s.to_str())
        .context("Expected a UTF-8 input name")?;

    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .to_owned();

    fs::create_dir_all(&parent).await?;
    let dir = spawn_blocking(move || tempfile::tempdir_in(parent)).await??;

    let (problem, log) = match input.extension().and_then(|ext| ext.to_str()) {
        Some("bc") if raw => {
            sea.export_raw_bitcode(input, id, &dir.path().join("original.bc"), timeout)
                .await?
        }
        Some("bc") => sea.export_bitcode(input, id, timeout).await?,
        Some("smt2") if !raw => (
            Problem::parse(id, fs::read_to_string(input).await?)?,
            String::new(),
        ),
        _ => bail!("Expected .bc for --raw, otherwise prepared .bc or fixedpoint .smt2"),
    };

    fs::write(dir.path().join("original.smt2"), problem.source()).await?;

    fs::write(
        dir.path().join("task.json"),
        serde_json::to_vec_pretty(problem.task())?,
    )
    .await?;

    if !problem.task().export_command.is_empty() {
        fs::write(dir.path().join("seahorn.log"), log).await?;
    }

    fs::rename(dir.path(), out)
        .await
        .context("Cannot publish prepared task")?;

    output::print(problem.task()).await
}

pub async fn load(dir: &Path) -> Result<(Problem, VerificationTask)> {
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

    Ok((problem, task))
}
