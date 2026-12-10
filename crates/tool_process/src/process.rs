use anyhow::{Context, Result, ensure};
use std::process::Stdio;
use std::time::Duration;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio::process::Command;
use tokio::task::spawn_blocking;
use tokio::time::timeout;

pub const MAX_OUTPUT_BYTES: usize = 2 * 1024 * 1024;

pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

pub async fn run(
    command: &mut Command,
    limit: impl Into<Option<Duration>>,
) -> Result<Option<Output>> {
    let (stdout, child_stdout) = capture_file().await?;
    let (stderr, child_stderr) = capture_file().await?;

    let mut child = command
        .kill_on_drop(true)
        .stdin(Stdio::null())
        .stdout(child_stdout)
        .stderr(child_stderr)
        .spawn()
        .with_context(|| format!("Cannot start {:?}", command.as_std().get_program()))?;

    let wait = match limit.into() {
        Some(limit) => timeout(limit, child.wait()).await,
        None => Ok(child.wait().await),
    };

    let Ok(status) = wait else {
        child.kill().await?;
        return Ok(None);
    };

    Ok(Some(Output {
        success: status?.success(),
        stdout: read_output(stdout).await?,
        stderr: read_output(stderr).await?,
    }))
}

async fn capture_file() -> Result<(File, Stdio)> {
    spawn_blocking(|| {
        let file = tempfile::tempfile()?;
        let child_file = file.try_clone()?;
        Ok((File::from_std(file), Stdio::from(child_file)))
    })
    .await?
}

async fn read_output(mut file: File) -> Result<String> {
    file.rewind().await?;
    let mut bytes = Vec::new();
    file.take(MAX_OUTPUT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .await?;
    ensure!(bytes.len() <= MAX_OUTPUT_BYTES, "Tool output exceeds 2 MiB");
    Ok(String::from_utf8(bytes)?)
}
