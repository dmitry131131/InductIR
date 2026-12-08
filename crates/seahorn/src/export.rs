use crate::Checks;
use crate::entry::validate_entry;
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
        limit: Duration,
    ) -> Result<Export> {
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
            additional_frontend_commands: Vec::new(),
            entry_point: "main".into(),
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
        let remaining = || limit.saturating_sub(start.elapsed());

        if let Some(entry) = &self.entry {
            validate_entry(&snapshot, entry, remaining()).await?;
        }

        let sea = self.executable.as_path();
        let seapp = sea.with_file_name("seapp");
        let mut stages: Vec<(&Path, &[&str], &str)> = Vec::new();

        // Instrument before preprocessing can remove out-of-bounds accesses.
        if self.checks.bounds_check {
            stages.push((
                &seapp,
                &[
                    "--fat-bnd-check",
                    "--horn-bnd-chk-slots=false",
                    "--horn-bnd-chk-vac=false",
                ],
                "bounds.bc",
            ));
        }

        if self.checks.null_check {
            stages.extend_from_slice(&[
                (sea, &["pp"], "preprocessed.bc"),
                (sea, &["ndc-inst"], "instrumented.bc"),
                (sea, &["ms"], "mixed.bc"),
                (sea, &["opt", "-O0"], "normalized.bc"),
            ]);
        } else {
            stages.push((sea, &["fe", "-m64", "-O0"], "normalized.bc"));
        }

        let mut commands = Vec::new();
        let mut log = String::new();
        let mut source = "original.bc";

        for (executable, flags, output) in stages {
            let stage = flags[0];
            let mut args: Vec<_> = flags.iter().map(|s| s.to_string()).collect();

            if matches!(stage, "fe" | "pp")
                && let Some(entry) = &self.entry
            {
                args.push(format!("--entry={entry}"));
            }

            let mut command = Command::new(executable);
            command.args(&args);
            command
                .arg(dir.path().join(source))
                .arg("-o")
                .arg(dir.path().join(output));

            let result = inductir_tool_process::run(&mut command, remaining())
                .await?
                .with_context(|| format!("SeaHorn {stage} timed out"))?;

            ensure!(
                result.success,
                "SeaHorn {stage} failed: {} {}",
                result.stderr,
                result.stdout
            );

            log.push_str(&result.stdout);
            log.push_str(&result.stderr);
            args.extend([source.into(), "-o".into(), output.into()]);
            args.insert(0, executable.display().to_string());
            commands.push(args);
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
