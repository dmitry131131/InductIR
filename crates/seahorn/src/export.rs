use anyhow::{Context, Result, ensure};
use std::ffi::OsStr;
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
    pub original_bitcode: Vec<u8>,
    pub smtlib: String,
    pub llvm_ir: Option<String>,
    pub log: String,
    pub frontend_command: Vec<String>,
    pub export_command: Vec<String>,
}

pub struct SeaHorn {
    executable: PathBuf,
}

impl SeaHorn {
    pub fn new(executable: impl Into<PathBuf>) -> Self {
        Self {
            executable: executable.into(),
        }
    }

    pub async fn export_bitcode(
        &self,
        input: &Path,
        include_llvm_ir: bool,
        limit: Duration,
    ) -> Result<Export> {
        let start = Instant::now();

        ensure!(
            input.extension() == Some(OsStr::new("bc")),
            "Expected an LLVM bitcode file"
        );

        let bytes = fs::read(input).await?;
        self.export_prepared(
            bytes,
            input,
            include_llvm_ir,
            limit.saturating_sub(start.elapsed()),
        )
        .await
    }

    async fn export_prepared(
        &self,
        bytes: Vec<u8>,
        input_name: &Path,
        include_llvm_ir: bool,
        limit: Duration,
    ) -> Result<Export> {
        let start = Instant::now();
        validate_bitcode(&bytes)?;
        let dir = spawn_blocking(tempfile::tempdir).await??;
        let snapshot = dir.path().join("input.bc");
        let output = dir.path().join("original.smt2");
        let ir_path = dir.path().join("input.ll");
        fs::write(&snapshot, &bytes).await?;
        let mut command = Command::new(&self.executable);
        command.arg("horn").arg(&snapshot).arg("-o").arg(&output);

        if include_llvm_ir {
            command.arg("--oll").arg(&ir_path);
        }

        let result =
            inductir_tool_process::run(&mut command, limit.saturating_sub(start.elapsed()))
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

        let mut export_command = vec![
            self.executable.display().to_string(),
            "horn".into(),
            input_name.display().to_string(),
            "-o".into(),
            "original.smt2".into(),
        ];

        let llvm_ir = if include_llvm_ir {
            export_command.extend(["--oll".into(), "input.ll".into()]);

            Some(
                fs::read_to_string(ir_path)
                    .await
                    .context("Expected SeaHorn to produce LLVM IR")?,
            )
        } else {
            None
        };

        Ok(Export {
            original_bitcode: bytes,
            smtlib: source,
            llvm_ir,
            log: format!("{}{}", result.stdout, result.stderr),
            frontend_command: Vec::new(),
            export_command,
        })
    }

    pub async fn export_raw_bitcode(
        &self,
        input: &Path,
        include_llvm_ir: bool,
        limit: Duration,
    ) -> Result<Export> {
        let start = Instant::now();
        let raw = fs::read(input).await?;
        validate_bitcode(&raw)?;
        let dir = spawn_blocking(tempfile::tempdir).await??;
        let snapshot = dir.path().join("original.bc");
        fs::write(&snapshot, &raw).await?;
        let normalized = dir.path().join("normalized.bc");
        let mut command = Command::new(&self.executable);

        command
            .args(["fe", "-m64", "-O0"])
            .arg(&snapshot)
            .arg("-o")
            .arg(&normalized);

        let result =
            inductir_tool_process::run(&mut command, limit.saturating_sub(start.elapsed()))
                .await?
                .context("SeaHorn frontend timed out")?;

        ensure!(
            result.success,
            "SeaHorn frontend failed: {} {}",
            result.stderr,
            result.stdout
        );

        let normalized = fs::read(&normalized).await?;
        let mut export = self
            .export_prepared(
                normalized,
                Path::new("normalized.bc"),
                include_llvm_ir,
                limit.saturating_sub(start.elapsed()),
            )
            .await?;

        export.original_bitcode = raw;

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
