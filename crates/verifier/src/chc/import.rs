use super::{Problem, digest};
use anyhow::{Result, ensure};
use inductir_seahorn::Export;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::fs;

pub struct SeaHorn {
    pub(crate) tool: inductir_seahorn::SeaHorn,
}

impl SeaHorn {
    pub fn new(executable: impl Into<PathBuf>) -> Self {
        Self {
            tool: inductir_seahorn::SeaHorn::new(executable),
        }
    }

    pub async fn export_bitcode(
        &self,
        input: &Path,
        id: &str,
        limit: Duration,
    ) -> Result<(Problem, String)> {
        ensure!(
            input.extension() == Some(OsStr::new("bc")),
            "Expected an LLVM bitcode file"
        );

        let bytes = fs::read(input).await?;
        let export = self.tool.export_bitcode(&bytes, input, limit).await?;
        import(id, &bytes, export)
    }

    pub async fn export_raw_bitcode(
        &self,
        input: &Path,
        id: &str,
        saved_input: &Path,
        limit: Duration,
    ) -> Result<(Problem, String)> {
        let start = Instant::now();
        let bytes = fs::read(input).await?;

        let export = self
            .tool
            .export_raw_bitcode(&bytes, saved_input, limit.saturating_sub(start.elapsed()))
            .await?;

        import(id, &bytes, export)
    }
}

fn import(id: &str, bytes: &[u8], export: Export) -> Result<(Problem, String)> {
    let mut problem = Problem::parse(id, export.smtlib)?;
    problem.task.input_digest = digest(bytes);
    problem.task.entry_point = Some("main".into());
    problem.task.frontend_command = export.frontend_command;
    problem.task.export_command = export.export_command;
    Ok((problem, export.log))
}

pub async fn export_bitcode(
    sea: &Path,
    input: &Path,
    id: &str,
    limit: Duration,
) -> Result<(Problem, String)> {
    SeaHorn::new(sea).export_bitcode(input, id, limit).await
}

pub async fn export_raw_bitcode(
    sea: &Path,
    input: &Path,
    id: &str,
    saved_input: &Path,
    limit: Duration,
) -> Result<(Problem, String)> {
    SeaHorn::new(sea)
        .export_raw_bitcode(input, id, saved_input, limit)
        .await
}
