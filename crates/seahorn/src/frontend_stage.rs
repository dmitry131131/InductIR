use anyhow::{Context, Result, ensure};
use inductir_instrumentation::{Pass, PassManager};
use std::path::Path;
use std::time::Duration;
use tokio::{fs, process::Command, task::spawn_blocking, time::timeout};

pub(super) enum FrontendStage<'a> {
    Tool(&'a Path, &'a [&'a str]),
    Instrument(Pass),
}

impl FrontendStage<'_> {
    pub(super) async fn run(
        self,
        dir: &Path,
        source: &str,
        output: &str,
        entry: Option<&str>,
        limit: Option<Duration>,
        log: &mut String,
    ) -> Result<Vec<String>> {
        let input_path = dir.join(source);
        let output_path = dir.join(output);

        let mut command = match self {
            Self::Instrument(pass) => {
                let instrument = async {
                    let bitcode = fs::read(input_path).await?;

                    let result = spawn_blocking(move || PassManager::new(&[pass]).run(&bitcode))
                        .await?
                        .with_context(|| format!("Instrumentation pass {pass} failed"))?;

                    fs::write(output_path, result).await?;
                    anyhow::Ok(())
                };

                match limit {
                    Some(limit) => timeout(limit, instrument)
                        .await
                        .with_context(|| format!("Instrumentation pass {pass} timed out"))??,
                    None => instrument.await?,
                }

                // Record the standalone equivalent for replaying this library call.
                vec!["inductir-instrument".into(), pass.to_string()]
            }
            Self::Tool(executable, flags) => {
                let stage = flags[0];
                let mut args: Vec<_> = flags.iter().map(|s| s.to_string()).collect();

                if matches!(stage, "fe" | "pp")
                    && let Some(entry) = entry
                {
                    args.push(format!("--entry={entry}"));
                }

                let mut cmd = Command::new(executable);
                cmd.args(&args).arg(input_path).arg("-o").arg(output_path);

                let result = inductir_tool_process::run(&mut cmd, limit)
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
                args.insert(0, executable.display().to_string());
                args
            }
        };

        command.extend([source.into(), "-o".into(), output.into()]);
        Ok(command)
    }
}
