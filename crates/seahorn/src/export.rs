use crate::Checks;
use crate::entry::validate_entry;
use crate::frontend_stage::FrontendStage::{Instrument, Tool};
use anyhow::{Context, Result, ensure};
use inductir_instrumentation::Pass;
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
    pub additional_frontend_commands: Vec<Vec<String>>,
    pub entry_point: String,
    pub export_command: Vec<String>,
}

pub struct SeaHorn {
    executable: PathBuf,
    entry: Option<String>,
    checks: Checks,
}

impl SeaHorn {
    pub fn new(executable: impl Into<PathBuf>) -> Self {
        Self {
            executable: executable.into(),
            entry: None,
            checks: Checks::default(),
        }
    }

    pub fn with_frontend(mut self, entry: Option<String>, checks: Checks) -> Self {
        self.entry = entry;
        self.checks = checks;
        self
    }

    pub async fn export_bitcode(
        &self,
        input: &Path,
        include_llvm_ir: bool,
        limit: impl Into<Option<Duration>>,
    ) -> Result<Export> {
        let limit = limit.into();
        let start = Instant::now();

        ensure!(
            input.extension() == Some(OsStr::new("bc")),
            "Expected an LLVM bitcode file"
        );

        ensure!(
            self.entry.is_none() && !self.checks.any_enabled(),
            "Entry selection and memory instrumentation require raw bitcode"
        );

        let bytes = fs::read(input).await?;
        self.export_prepared(
            bytes,
            input,
            include_llvm_ir,
            limit.map(|d| d.saturating_sub(start.elapsed())),
        )
        .await
    }

    async fn export_prepared(
        &self,
        bytes: Vec<u8>,
        input_name: &Path,
        include_llvm_ir: bool,
        limit: Option<Duration>,
    ) -> Result<Export> {
        let start = Instant::now();
        validate_bitcode(&bytes)?;
        let dir = spawn_blocking(tempfile::tempdir).await??;
        let snapshot = dir.path().join("input.bc");
        let output = dir.path().join("original.smt2");
        let ir_path = dir.path().join("input.ll");
        fs::write(&snapshot, &bytes).await?;
        let mut command = Command::new(&self.executable);
        command
            .args(["horn", "--step=small"])
            .arg(&snapshot)
            .arg("-o")
            .arg(&output);

        if include_llvm_ir {
            command.arg("--oll").arg(&ir_path);
        }

        let result = inductir_tool_process::run(
            &mut command,
            limit.map(|d| d.saturating_sub(start.elapsed())),
        )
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
            "--step=small".into(),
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
            additional_frontend_commands: Vec::new(),
            entry_point: "main".into(),
            export_command,
        })
    }

    pub async fn export_raw_bitcode(
        &self,
        input: &Path,
        include_llvm_ir: bool,
        limit: impl Into<Option<Duration>>,
    ) -> Result<Export> {
        let limit = limit.into();
        let start = Instant::now();
        let raw = fs::read(input).await?;
        validate_bitcode(&raw)?;
        let dir = spawn_blocking(tempfile::tempdir).await??;
        let snapshot = dir.path().join("original.bc");
        fs::write(&snapshot, &raw).await?;
        let remaining = || limit.map(|d| d.saturating_sub(start.elapsed()));

        if let Some(entry) = &self.entry {
            validate_entry(&snapshot, entry, remaining()).await?;
        }

        let sea = self.executable.as_path();
        let seapp = sea.with_file_name("seapp");
        let mut stages = Vec::new();

        // Instrument before preprocessing can remove out-of-bounds accesses.
        if self.checks.bounds_check {
            stages.push((
                Tool(
                    &seapp,
                    &[
                        "--fat-bnd-check",
                        "--horn-bnd-chk-slots=false",
                        "--horn-bnd-chk-vac=false",
                    ],
                ),
                "bounds.bc",
            ));
        }

        if self.checks.null_check {
            stages.extend([
                (Tool(sea, &["pp"]), "preprocessed.bc"),
                (Instrument(Pass::StructFieldNull), "struct-fields.bc"),
                (Tool(sea, &["ndc-inst"]), "instrumented.bc"),
                (Tool(sea, &["ms"]), "mixed.bc"),
                (Tool(sea, &["opt", "-O0"]), "normalized.bc"),
            ]);
        } else {
            stages.push((Tool(sea, &["fe", "-m64", "-O0"]), "normalized.bc"));
        }

        let mut commands = Vec::new();
        let mut log = String::new();
        let mut source = "original.bc";

        for (stage, output) in stages {
            let command = stage
                .run(
                    dir.path(),
                    source,
                    output,
                    self.entry.as_deref(),
                    remaining(),
                    &mut log,
                )
                .await?;

            commands.push(command);
            source = output;
        }

        let normalized = fs::read(dir.path().join(source)).await?;

        let mut export = self
            .export_prepared(normalized, Path::new(source), include_llvm_ir, remaining())
            .await?;

        export.original_bitcode = raw;
        export.entry_point = self.entry.as_deref().unwrap_or("main").to_owned();
        let mut commands = commands.into_iter();
        export.frontend_command = commands.next().unwrap_or_default();
        export.additional_frontend_commands = commands.collect();
        log.push_str(&export.log);
        export.log = log;
        Ok(export)
    }
}
