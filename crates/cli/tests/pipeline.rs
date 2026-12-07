use std::path::{Path, PathBuf};
use std::process::Output;
use tempfile::{TempDir, tempdir};
use tokio::fs;
use tokio::process::Command;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_inductir"))
}

async fn run(args: &[&str], status: &str) {
    let output = cli().args(args).output().await.unwrap();
    assert_status(&output, status);
}

fn assert_status(output: &Output, status: &str) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, format!("{status}\n").into_bytes());
}

fn assert_failure(output: &Output, message: &str) {
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(message), "{stderr}");
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(format!("{name}.smt2"))
}

async fn workspace() -> TempDir {
    tokio::task::spawn_blocking(tempdir).await.unwrap().unwrap()
}

#[tokio::test]
async fn baseline_uses_the_linked_solver_and_reports_a_short_status() {
    let source = fixture("counter");
    let input = source.to_str().unwrap();

    let output = cli()
        .env("PATH", "")
        .args(["verify", "--mode", "baseline", input])
        .output()
        .await
        .unwrap();

    assert_status(&output, "SAFE");
    run(&["verify", "--rlimit", "1", input], "UNKNOWN").await;

    let array = fixture("array_monotonic_set");
    run(&["verify", "--qgen", array.to_str().unwrap()], "SAFE").await;
}

#[tokio::test]
async fn verify_replaces_the_intermediate_commands() {
    for subcommand in ["prepare", "check-candidate"] {
        let output = cli().arg(subcommand).output().await.unwrap();
        assert_failure(&output, subcommand);
    }
}

#[tokio::test]
async fn changed_legacy_source_and_unsupported_rules_fail_closed() {
    let dir = workspace().await;
    let source = dir.path().join("original.smt2");
    let original = fs::read_to_string(fixture("counter")).await.unwrap();
    fs::write(&source, &original).await.unwrap();

    fs::write(
        dir.path().join("task.json"),
        r#"{"schema_version":1,"task_id":"counter","chc_digest":"ffaebaba65b5ca281dce8794b4f712a1be61f52c97c979ce8bd7973a8bcf4fe1","input_digest":"ffaebaba65b5ca281dce8794b4f712a1be61f52c97c979ce8bd7973a8bcf4fe1","entry_point":null,"property":"Unreachability of error","declarations":{"i":"Int"},"predicates":{"error":[],"loop":["Int"]},"clauses":[],"query":"error","export_command":[]}"#,
    )
    .await
    .unwrap();

    let legacy = dir.path().to_str().unwrap();
    run(&["verify", legacy], "SAFE").await;

    fs::write(&source, original.replace("(< i 10)", "(< i 11)"))
        .await
        .unwrap();
    let output = cli().args(["verify", legacy]).output().await.unwrap();
    assert_failure(&output, "digest mismatch");

    for (modified, diagnostic) in [
        (
            original.replace("(query error)", "(assert false)\n(query error)"),
            "Unsupported SMT command",
        ),
        (
            original.replace("(loop i) (> i 10)", "(let ((p (loop i))) (not p)) (> i 10)"),
            "Relational premise under unsupported operator",
        ),
    ] {
        fs::write(&source, modified).await.unwrap();
        let output = cli().arg("verify").arg(&source).output().await.unwrap();
        assert_failure(&output, diagnostic);
    }
}

#[tokio::test]
async fn hybrid_uses_the_stub_without_agent_arguments_or_artifacts() {
    let dir = workspace().await;
    let source = dir.path().join("counter.smt2");
    let original = fs::read_to_string(fixture("counter")).await.unwrap();
    let args = ["verify", "--mode", "hybrid", source.to_str().unwrap()];

    for (chc, status) in [
        (original.clone(), "SAFE"),
        (original.replace("(> i 10)", "(> i 9)"), "UNKNOWN"),
    ] {
        fs::write(&source, chc).await.unwrap();

        let output = cli()
            .current_dir(dir.path())
            .env("PATH", "")
            .args(args)
            .output()
            .await
            .unwrap();

        assert_status(&output, status);
    }

    let output = cli()
        .args(args)
        .args(["--agent", "unused"])
        .output()
        .await
        .unwrap();
    assert_failure(&output, "unexpected argument '--agent'");

    let mut entries = fs::read_dir(dir.path()).await.unwrap();
    assert_eq!(
        entries.next_entry().await.unwrap().unwrap().file_name(),
        "counter.smt2"
    );
    assert!(entries.next_entry().await.unwrap().is_none());
}

#[tokio::test]
#[ignore = "requires the default development shell with SeaHorn and LLVM 14"]
async fn baseline_reports_reachable_error_from_raw_bitcode() {
    let dir = workspace().await;
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/counter.c");
    let raw = dir.path().join("counter.bc");

    let compile = Command::new("clang")
        .args(["-O1", "-Xclang", "-disable-llvm-passes", "-emit-llvm", "-c"])
        .arg("-DINDUCTIR_BUG")
        .arg(source)
        .arg("-o")
        .arg(&raw)
        .output()
        .await
        .unwrap();

    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );

    let output = cli()
        .current_dir(dir.path())
        .args(["verify", "--raw", raw.to_str().unwrap()])
        .output()
        .await
        .unwrap();

    assert_status(&output, "UNKNOWN");

    let mut entries = fs::read_dir(dir.path()).await.unwrap();
    assert_eq!(
        entries.next_entry().await.unwrap().unwrap().file_name(),
        "counter.bc"
    );
    assert!(entries.next_entry().await.unwrap().is_none());
}
