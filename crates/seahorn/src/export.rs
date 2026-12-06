use anyhow::{Context, Result, ensure};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::fs;
use tokio::process::Command;
use tokio::task::spawn_blocking;

fn validate_bitcode(bytes: &[u8]) -> Result<()> {
    ensure!(
        bytes.starts_with(b"BC\xc0\xde") || bytes.starts_with(&[0xde, 0xc0, 0x17, 0x0b]),
        "Missing LLVM bitcode header"
    );

    Ok(())
}

pub struct Export {
    pub smtlib: String,
    pub log: String,
    pub frontend_command: Vec<String>,
    pub export_command: Vec<String>,
}

pub struct SeaHorn {
    pub(crate) executable: PathBuf,
}

impl SeaHorn {
    pub fn new(executable: impl Into<PathBuf>) -> Self {
        Self {
            executable: executable.into(),
        }
    }

    pub async fn export_bitcode(
        &self,
        bytes: &[u8],
        input_name: &Path,
        limit: Duration,
    ) -> Result<Export> {
        validate_bitcode(bytes)?;
        let dir = spawn_blocking(tempfile::tempdir).await??;
        let snapshot = dir.path().join("input.bc");
        let output = dir.path().join("original.smt2");
        fs::write(&snapshot, bytes).await?;
        let mut command = Command::new(&self.executable);
        command.arg("horn").arg(&snapshot).arg("-o").arg(&output);

        let result = inductir_tool_process::run(&mut command, limit)
            .await?
            .context("SeaHorn export timed out")?;

        ensure!(
            result.success,
            "SeaHorn export failed: {} {}",
            result.stderr,
            result.stdout
        );

        let source = fs::read_to_string(output)
            .await
            .context("Expected SeaHorn to produce SMT-LIB")?;

        let export_command = vec![
            self.executable.display().to_string(),
            "horn".into(),
            input_name.display().to_string(),
            "-o".into(),
            "original.smt2".into(),
        ];

        Ok(Export {
            smtlib: source,
            log: format!("{}{}", result.stdout, result.stderr),
            frontend_command: Vec::new(),
            export_command,
        })
    }

    pub async fn export_raw_bitcode(
        &self,
        raw: &[u8],
        saved_input: &Path,
        limit: Duration,
    ) -> Result<Export> {
        let start = Instant::now();
        validate_bitcode(raw)?;
        fs::write(saved_input, raw).await?;
        let dir = spawn_blocking(tempfile::tempdir).await??;
        let normalized = dir.path().join("normalized.bc");
        let mut command = Command::new(&self.executable);

        command
            .args(["fe", "-m64", "-O0"])
            .arg(saved_input)
            .arg("-o")
            .arg(&normalized);

        let result = inductir_tool_process::run(&mut command, limit)
            .await?
            .context("SeaHorn frontend timed out")?;

        ensure!(
            result.success,
            "SeaHorn frontend failed: {} {}",
            result.stderr,
            result.stdout
        );

        let mut export = self
            .export_bitcode(
                &fs::read(&normalized).await?,
                Path::new("normalized.bc"),
                limit.saturating_sub(start.elapsed()),
            )
            .await?;

        export.frontend_command = vec![
            self.executable.display().to_string(),
            "fe".into(),
            "-m64".into(),
            "-O0".into(),
            "original.bc".into(),
            "-o".into(),
            "normalized.bc".into(),
        ];

        export.log = format!("{}{}{}", result.stdout, result.stderr, export.log);
        Ok(export)
    }
}
