use crate::SeaHorn;
use anyhow::{Context, Result, ensure};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;
use tokio::fs;
use tokio::process::Command;

// The array used by nd_int is identified by its reference in the harness,
// since SeaHorn can emit arrays for several external functions.
static VALUES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"@__seahorn_get_value_i32\(i32 %[^,]+, i32\* getelementptr inbounds \(\[(\d+) x i32\], \[\d+ x i32\]\* (@[\w.$-]+), i32 0, i32 0\), i32 (\d+)\)").unwrap()
});

fn inputs(harness: &str) -> Result<Vec<i32>> {
    let Some((_, tail)) = harness.split_once("define i32 @nd_int() {") else {
        return Ok(Vec::new());
    };

    let (body, _) = tail
        .split_once("\n}")
        .context("Incomplete nd_int harness")?;

    let captures = VALUES
        .captures(body)
        .context("Unsupported nd_int harness")?;

    let count = captures[1].parse::<usize>()?;

    ensure!(
        count <= 65536 && count == captures[3].parse::<usize>()?,
        "Unsupported nd_int witness length"
    );

    let prefix = format!("{} = private constant [{count} x i32] ", &captures[2]);

    let initializer = harness
        .lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .context("Missing nd_int witness array")?;

    if initializer == "zeroinitializer" {
        return Ok(vec![0; count]);
    }

    let elements = initializer
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .context("Unsupported nd_int witness initializer")?;

    let values = elements
        .split(',')
        .map(|item| {
            Ok(item
                .trim()
                .strip_prefix("i32 ")
                .context("Expected an i32 witness")?
                .parse()?)
        })
        .collect::<Result<Vec<_>>>()?;

    ensure!(values.len() == count, "Incomplete nd_int witness");
    Ok(values)
}

impl SeaHorn {
    pub async fn witness_inputs(
        &self,
        snapshot: &Path,
        harness: &Path,
        budget: Duration,
    ) -> Result<Vec<i32>> {
        ensure!(!budget.is_zero(), "Counterexample extraction timed out");
        let mut command = Command::new(&self.executable);

        // Keep intermediate rules so short error paths survive in the proof trace.
        command
            .args(["pf", "-m64", "-O0", "--horn-subsumption=false"])
            .arg(format!("--cpu={}", budget.as_secs().saturating_add(1)))
            .arg(format!("--cex={}", harness.display()))
            .arg(snapshot);

        let result = inductir_tool_process::run(&mut command, budget)
            .await?
            .context("Counterexample extraction timed out")?;

        ensure!(
            result.success && result.stdout.lines().any(|line| line.trim() == "sat"),
            "SeaHorn could not produce a reachable counterexample: {}",
            result.stderr
        );

        ensure!(
            fs::metadata(harness)
                .await
                .with_context(|| format!(
                    "Missing SeaHorn counterexample: {}",
                    result.stderr.trim()
                ))?
                .len()
                <= inductir_tool_process::MAX_OUTPUT_BYTES as u64,
            "SeaHorn counterexample exceeds 2 MiB"
        );

        inputs(&fs::read_to_string(harness).await?)
    }
}
