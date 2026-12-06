use inductir_protocol::{CandidateSet, Interpretation};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Output;
use tempfile::{TempDir, tempdir};
use tokio::fs;
use tokio::process::Command;

async fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_inductir"))
        .args(args)
        .output()
        .await
        .unwrap()
}

async fn run(args: &[&str]) -> Value {
    let output = cli(args).await;

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    serde_json::from_slice(&output.stdout).unwrap()
}

fn fixture(name: &str, extension: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(format!("{name}.{extension}"))
}

struct Prepared {
    _dir: TempDir,
    task: String,
    saved: PathBuf,
    candidate: CandidateSet,
}

impl Prepared {
    async fn new(name: &str) -> Self {
        let dir = tokio::task::spawn_blocking(tempdir).await.unwrap().unwrap();
        let task = dir.path().join("task").to_str().unwrap().to_owned();
        run(&[
            "prepare",
            fixture(name, "smt2").to_str().unwrap(),
            "--out",
            &task,
        ])
        .await;
        let candidate =
            serde_json::from_slice(&fs::read(fixture(name, "json")).await.unwrap()).unwrap();
        let saved = dir.path().join("response.json");
        Self {
            _dir: dir,
            task,
            saved,
            candidate,
        }
    }

    async fn check(&self) -> Value {
        fs::write(&self.saved, serde_json::to_vec(&self.candidate).unwrap())
            .await
            .unwrap();
        run(&["check-candidate", &self.task, self.saved.to_str().unwrap()]).await
    }
}

#[tokio::test]
async fn rejects_invalid_interpretations_before_starting_solver() {
    let mut case = Prepared::new("counter").await;
    let original = case.candidate.clone();

    for formula in [
        "arg0",
        "(< i 10)",
        "true (exit)",
        "(= arg0 false)",
        "(loop arg0)",
    ] {
        case.candidate.interpretations[0].expression = formula.into();
        let feedback = case.check().await;
        assert_eq!(feedback["feedback"]["decision"], "rejected");
        assert_eq!(feedback["feedback"]["checked"], 0);
    }

    for replacement in [
        vec![],
        vec![original.interpretations[0].clone(); 2],
        vec![Interpretation {
            predicate_id: "unrecognized".into(),
            expression: "true".into(),
        }],
    ] {
        case.candidate.interpretations = replacement;
        assert_eq!(case.check().await["feedback"]["decision"], "rejected");
    }

    case.candidate = original;
    case.candidate.chc_digest = "other".into();
    assert_eq!(case.check().await["feedback"]["decision"], "rejected");
}

#[tokio::test]
async fn changed_source_and_unsupported_commands_fail_closed() {
    let case = Prepared::new("counter").await;
    let source = Path::new(&case.task).join("original.smt2");
    let original = fs::read_to_string(&source).await.unwrap();

    for modified in [
        original.replace("(< i 10)", "(< i 11)"),
        original.replace("(query error)", "(assert false)\n(query error)"),
        original.replace("(loop i) (> i 10)", "(let ((p (loop i))) (not p)) (> i 10)"),
    ] {
        fs::write(&source, modified).await.unwrap();
        let output = cli(&["verify", &case.task]).await;
        assert!(!output.status.success());
        let diagnostic: Value = serde_json::from_slice(&output.stderr).unwrap();
        assert!(diagnostic["error"].is_string());
    }
}

#[tokio::test]
async fn scalar_checks_include_initialization_safety_and_original_query() {
    let mut case = Prepared::new("counter").await;
    let original = case.candidate.clone();
    assert_eq!(run(&["verify", &case.task]).await["status"], "SAFE");
    assert_eq!(case.check().await["feedback"]["checked"], 4);

    for (index, formula, expected) in [
        (0, "false", "rule-1"),
        (0, "true", "rule-3"),
        (1, "true", "query"),
    ] {
        case.candidate = original.clone();
        case.candidate.interpretations[index].expression = formula.into();
        let report = case.check().await;
        assert_eq!(report["status"], "UNKNOWN");
        assert_eq!(report["feedback"]["failed"]["id"], expected);
        assert!(report["feedback"]["model"].is_string());

        if expected == "rule-3" {
            let model = report["feedback"]["model"].as_str().unwrap();
            assert!(model.contains("(define-fun i () Int"), "{model}");
        }
    }

    let report = run(&[
        "check-candidate",
        "--rlimit",
        "1",
        &case.task,
        fixture("counter", "json").to_str().unwrap(),
    ])
    .await;

    assert_eq!(report["feedback"]["decision"], "inconclusive");
}

#[tokio::test]
async fn solver_runs_without_executables_on_path() {
    let case = Prepared::new("counter").await;
    let candidate = fixture("counter", "json");

    for args in [
        vec!["verify", &case.task],
        vec!["check-candidate", &case.task, candidate.to_str().unwrap()],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_inductir"))
            .env("PATH", "")
            .args(&args)
            .output()
            .await
            .unwrap();

        assert!(output.status.success(), "{output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["status"], "SAFE");
    }

    let report = run(&["verify", "--rlimit", "1", &case.task]).await;
    assert_eq!(report["status"], "UNKNOWN");
    assert!(report["reason"].as_str().unwrap().contains("resource"));
}

#[tokio::test]
async fn array_invariant_covers_ten_rules_and_query() {
    let mut case = Prepared::new("array_monotonic_set").await;
    let result = case.check().await;
    assert_eq!(result["status"], "SAFE");
    assert_eq!(result["feedback"]["checked"], 11);
    assert_eq!(
        run(&["verify", "--qgen", &case.task]).await["status"],
        "SAFE"
    );
    case.candidate.interpretations[3].expression = "(and (<= 0 arg4) (<= arg4 arg5))".into();
    let report = case.check().await;
    assert_eq!(report["feedback"]["decision"], "rejected");
    assert_eq!(report["feedback"]["failed"]["id"], "rule-10");
}

async fn compile_bitcode(source: &Path, raw: &Path, flags: &[&str]) {
    let compile = Command::new("clang")
        .args(["-O1", "-Xclang", "-disable-llvm-passes", "-emit-llvm", "-c"])
        .args(flags)
        .arg(source)
        .arg("-o")
        .arg(raw)
        .output()
        .await
        .unwrap();

    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
}

#[tokio::test]
#[ignore = "requires the default development shell with SeaHorn and LLVM 14"]
async fn native_counter_requires_a_concrete_error() {
    let dir = tokio::task::spawn_blocking(tempdir).await.unwrap().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/counter.c");
    let raw = dir.path().join("counter.bc");

    for (name, flags) in [("safe", vec![]), ("bug", vec!["-DINDUCTIR_BUG"])] {
        let task = dir.path().join(name);
        let path = task.to_str().unwrap();

        compile_bitcode(&source, &raw, &flags).await;
        let metadata = run(&["prepare", "--raw", raw.to_str().unwrap(), "--out", path]).await;
        fs::remove_file(&raw).await.unwrap();
        let report = run(&["verify", path]).await;

        if name == "safe" {
            assert_eq!(report["status"], "SAFE");
            assert!(report.get("counterexample").is_none());
            continue;
        }

        assert_eq!(report["status"], "UNSAFE", "{report}");
        let input = report["counterexample"]["nd_int"].as_i64().unwrap();
        assert!((0..=10).contains(&input));
        assert_eq!(report["counterexample"]["source"], "seahorn");

        let missing_sea = dir.path().join("missing-sea");
        let unavailable = run(&["verify", "--sea", missing_sea.to_str().unwrap(), path]).await;
        assert_eq!(unavailable["solver_result"], "sat");
        assert_eq!(unavailable["status"], "UNKNOWN");
        assert!(unavailable.get("counterexample").is_none());

        let manual = run(&[
            "verify",
            "--sea",
            missing_sea.to_str().unwrap(),
            "--input",
            "3",
            path,
        ])
        .await;

        assert_eq!(manual["status"], "UNSAFE");
        assert_eq!(manual["counterexample"]["nd_int"], 3);
        assert_eq!(manual["counterexample"]["source"], "manual");

        assert_eq!(
            report["counterexample"]["input_digest"],
            metadata["input_digest"]
        );

        let missed = run(&["verify", "--input", "-1", path]).await;
        assert_eq!(missed["solver_result"], "sat");
        assert_eq!(missed["status"], "UNKNOWN");
        assert!(missed.get("counterexample").is_none());

        let original = task.join("original.bc");
        fs::write(&original, b"wrong bitcode").await.unwrap();
        let changed = run(&["verify", path]).await;
        assert_eq!(changed["status"], "UNKNOWN");

        assert!(
            changed["reason"]
                .as_str()
                .unwrap()
                .contains("digest mismatch")
        );

        fs::remove_file(original).await.unwrap();
        assert_eq!(run(&["verify", path]).await["status"], "UNKNOWN");

        let imported = dir.path().join("imported");

        run(&[
            "prepare",
            task.join("original.smt2").to_str().unwrap(),
            "--out",
            imported.to_str().unwrap(),
        ])
        .await;

        assert_eq!(
            run(&["verify", imported.to_str().unwrap()]).await["status"],
            "UNKNOWN"
        );
    }
}

#[tokio::test]
#[ignore = "requires the default development shell with SeaHorn and LLVM 14"]
async fn native_counter_replays_distinct_inputs_in_call_order() {
    let dir = tokio::task::spawn_blocking(tempdir).await.unwrap().unwrap();
    let source = dir.path().join("pair.c");
    let raw = dir.path().join("pair.bc");
    let task_path = dir.path().join("task");
    let task = task_path.to_str().unwrap();

    fs::write(
        &source,
        r#"
#include <seahorn/seahorn.h>
extern int nd_int(void);
int main(void) {
    int a = nd_int();
    int b = nd_int();
    sassert(a != -17 || b != 42);
    return 0;
}
"#,
    )
    .await
    .unwrap();

    compile_bitcode(&source, &raw, &[]).await;
    run(&["prepare", "--raw", raw.to_str().unwrap(), "--out", task]).await;
    let report = run(&["verify", task]).await;
    assert_eq!(report["status"], "UNSAFE", "{report}");

    assert_eq!(
        report["counterexample"]["nd_int_sequence"],
        json!([-17, 42])
    );
}
