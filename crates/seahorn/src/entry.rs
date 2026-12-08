use anyhow::{Context, Result, ensure};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;
use tokio::fs;
use tokio::process::Command;

pub(super) async fn validate_entry(snapshot: &Path, entry: &str, limit: Duration) -> Result<()> {
    // SeaHorn silently falls back to all functions on a miss and prefers an existing main.
    let listing = snapshot.with_extension("ll");
    let mut command = Command::new("llvm-dis");
    command
        .arg("--materialize-metadata")
        .arg(snapshot)
        .arg("-o")
        .arg(&listing);

    let result = inductir_tool_process::run(&mut command, limit)
        .await?
        .context("LLVM entry inspection timed out")?;

    ensure!(
        result.success,
        "Cannot inspect LLVM functions: {}",
        result.stderr
    );

    let ir = fs::read_to_string(listing).await?;
    let quoted = quoted_name(entry);
    let mut found = false;

    for line in ir.lines() {
        let definition = line.starts_with("define ");

        if !definition && !line.starts_with("declare ") {
            continue;
        }

        let name = function_name(line).context("Cannot read LLVM function name")?;

        ensure!(
            entry == "main" || name != "main",
            "Cannot select entry {entry:?}: this module already contains main"
        );

        found |= definition
            && (name == quoted
                || (name == entry && !name.starts_with(|c: char| c.is_ascii_digit() || c == '"')));
    }

    ensure!(found, "No defined LLVM function named {entry:?}");
    Ok(())
}

// LLVM prints a single function header line. Quoted type names may also contain '@'.
fn function_name(header: &str) -> Option<&str> {
    let mut quoted = false;

    for (index, ch) in header.match_indices(['"', '@']) {
        if ch == "\"" {
            quoted = !quoted;
        } else if !quoted {
            let name = &header[index + 1..];

            if let Some(inner) = name.strip_prefix('"') {
                return Some(&name[..inner.find('"')? + 2]);
            }

            return name.split_once('(').map(|(name, _)| name);
        }
    }

    None
}

fn quoted_name(name: &str) -> String {
    let mut quoted = String::from("\"");

    for byte in name.bytes() {
        if (b' '..=b'~').contains(&byte) && !matches!(byte, b'"' | b'\\') {
            quoted.push(char::from(byte));
        } else {
            write!(quoted, "\\{byte:02X}").expect("writing to a String");
        }
    }

    quoted.push('"');
    quoted
}
