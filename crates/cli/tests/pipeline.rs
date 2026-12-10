use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Output;
use std::time::Duration;
use tempfile::{TempDir, tempdir};
use tokio::fs;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::process::Command;
use tokio::time::timeout;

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
async fn log_level_controls_stderr_and_preserves_the_verdict() {
    let input = fixture("counter");

    for (args, show_info, show_debug) in [
        (vec!["verify"], false, false),
        (vec!["--log-level", "info", "verify"], true, false),
        (vec!["verify", "-l", "debug"], true, true),
    ] {
        let output = cli().args(args).arg(&input).output().await.unwrap();
        assert_status(&output, "SAFE");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            stderr.contains("Checking pending queries"),
            show_info,
            "{stderr}"
        );
        assert_eq!(
            stderr.contains("Verification settings"),
            show_debug,
            "{stderr}"
        );
    }

    let dir = workspace().await;
    let missing = dir.path().join("missing.bc");

    let output = cli()
        .args(["verify", "-l", "error"])
        .arg(&missing)
        .output()
        .await
        .unwrap();

    assert_failure(&output, "ERROR");
    assert_failure(&output, "Cannot load verification input");
    assert_failure(&output, &format!("Cannot open {}", missing.display()));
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
            "Background assertions",
        ),
        (
            original.replace("(loop i) (> i 10)", "(let ((p (loop i))) (not p)) (> i 10)"),
            "negative predicate",
        ),
    ] {
        fs::write(&source, modified).await.unwrap();
        let output = cli().arg("verify").arg(&source).output().await.unwrap();
        assert_failure(&output, diagnostic);
    }
}

#[tokio::test]
async fn hybrid_requests_and_checks_lemmas_without_writing_artifacts() {
    let dir = workspace().await;
    let source = dir.path().join("counter.smt2");
    let smtlib = fs::read_to_string(fixture("counter")).await.unwrap();
    fs::write(&source, &smtlib).await.unwrap();
    let args = ["verify", "--mode", "hybrid", source.to_str().unwrap()];

    let output = cli()
        .current_dir(dir.path())
        .args(args)
        .output()
        .await
        .unwrap();

    assert_failure(&output, "Cannot read configuration inductir.toml");

    let key = Some("test-key\"$LITERAL");

    for (provider, api_key, expression, status) in [
        ("openai", key, "(and (<= 0 arg0) (<= arg0 10))", "SAFE"),
        ("openai-compatible", None, "(>= arg0 0)", "SAFE"),
        ("anthropic", key, "false", "UNKNOWN"),
        ("anthropic", None, "(>= arg0 0)", "SAFE"),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base_url = format!("http://{}/proxy/v1/", listener.local_addr().unwrap());
        let submission = json!({"lemmas": [{"predicate_id": "loop", "expression": expression} ]});

        let mut command = cli();

        command
            .current_dir(dir.path())
            .env("PATH", "")
            .env("TEST_AGENT_BASE_URL", base_url)
            .env("TEST_AGENT_MODEL", "fixture-model")
            .args(args);

        let mut config = format!(
            "[agent]\nprovider = '{provider}'\nbase_url = '${{TEST_AGENT_BASE_URL}}'\nmodel = '$TEST_AGENT_MODEL'\n"
        );

        if status == "UNKNOWN" {
            config.push_str("max_turns = 1\n");
        }

        if let Some(api_key) = api_key {
            command.env("TEST_AGENT_KEY", api_key);
            config.push_str("api_key = '${TEST_AGENT_KEY}'\n");
        }

        let name = if provider == "openai-compatible" {
            command.args(["--config", "alternate.toml"]);
            "alternate.toml"
        } else {
            "inductir.toml"
        };

        fs::write(dir.path().join(name), config).await.unwrap();

        let response = match provider {
            "anthropic" => json!({
                "id": "msg_fixture", "type": "message", "model": "fixture-model", "role": "assistant",
                "content": [{"type": "tool_use", "id": "toolu_fixture", "name": "run_solver", "input": submission}],
                "stop_reason": "tool_use", "usage": {"input_tokens": 30, "output_tokens": 16}
            }),
            _ => json!({
                "id": "chatcmpl-fixture", "model": "fixture-model",
                "choices": [{"finish_reason": "tool_calls", "message": {
                    "role": "assistant", "content": null,
                    "tool_calls": [{"id": "call_fixture", "type": "function", "function": {
                        "name": "run_solver", "arguments": submission.to_string()
                    }}]
                }}]
            }),
        };

        let server = timeout(Duration::from_secs(10), serve_model(&listener, response));
        let (output, request) = tokio::join!(command.output(), server);
        assert_status(&output.unwrap(), status);
        let (headers, body) = request.unwrap();

        let schema = match provider {
            "anthropic" => {
                assert!(headers.starts_with("POST /proxy/v1/messages HTTP/1.1\r\n"));
                assert_eq!(header(&headers, "x-api-key"), api_key);
                assert_eq!(header(&headers, "anthropic-version"), Some("2023-06-01"));
                assert!(body["max_tokens"].as_u64().unwrap() > 0);
                assert_eq!(body["tool_choice"]["type"], "any");
                assert_eq!(body["tools"].as_array().unwrap().len(), 4);
                let tools = body["tools"].as_array().unwrap();
                assert!(tools.iter().any(|tool| tool["name"] == "get_smt"));
                assert!(tools.iter().any(|tool| tool["name"] == "finish_unknown"));
                assert!(tools.iter().any(|tool| tool["name"] == "check_lemmas"));
                &tools
                    .iter()
                    .find(|tool| tool["name"] == "run_solver")
                    .unwrap()["input_schema"]
            }
            _ => {
                assert!(headers.starts_with("POST /proxy/v1/chat/completions HTTP/1.1\r\n"));

                let expected = api_key.map(|key| format!("Bearer {key}"));
                assert_eq!(header(&headers, "authorization"), expected.as_deref());
                assert_eq!(body["tool_choice"], "required");
                let tools = body["tools"].as_array().unwrap();
                assert_eq!(tools.len(), 4);
                assert!(
                    tools
                        .iter()
                        .any(|tool| tool["function"]["name"] == "get_smt")
                );
                assert!(
                    tools
                        .iter()
                        .any(|tool| tool["function"]["name"] == "check_lemmas")
                );
                assert!(
                    tools
                        .iter()
                        .any(|tool| tool["function"]["name"] == "finish_unknown")
                );
                &tools
                    .iter()
                    .find(|tool| tool["function"]["name"] == "run_solver")
                    .unwrap()["function"]["parameters"]
            }
        };

        assert_eq!(schema["properties"]["lemmas"]["type"], "array");
        assert!(body.get("response_format").is_none());
        assert_eq!(body["model"], "fixture-model");

        let content = &body["messages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|message| message["role"] == "user")
            .unwrap()["content"];

        let text = content.as_str().or_else(|| content[0]["text"].as_str());
        let overview = text.unwrap();
        assert!(overview.contains("Unreachability of error"));
        assert!(overview.contains("3 rules"));
        assert!(overview.contains("loop"));
        assert!(!overview.contains("(loop 0)"));
        assert!(!overview.contains("LLVM"));
    }

    let mut entries = fs::read_dir(dir.path()).await.unwrap();
    let mut names = Vec::new();

    while let Some(entry) = entries.next_entry().await.unwrap() {
        names.push(entry.file_name());
    }

    names.sort();
    assert_eq!(names, ["alternate.toml", "counter.smt2", "inductir.toml"]);
}

#[tokio::test]
async fn hybrid_revises_lemmas_with_solver_feedback_within_the_turn_limit() {
    let dir = workspace().await;

    let invalid = json!({"lemmas": [{"predicate_id": "loop", "expression": "false"}]});

    let revised = json!({"lemmas": [
        {"predicate_id": "loop", "expression": "(<= arg0 10)"},
        {"predicate_id": "error", "expression": "false"}
    ]});

    let read = json!({});

    let turns = [
        ("get_smt", &read),
        ("run_solver", &invalid),
        ("check_lemmas", &revised),
        ("run_solver", &revised),
    ];

    for limit in [1, turns.len()] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base_url = format!("http://{}/v1", listener.local_addr().unwrap());

        fs::write(
            dir.path().join("inductir.toml"),
            format!("[agent]\nprovider = 'openai-compatible'\nbase_url = '{base_url}'\nmodel = 'fixture-model'\nmax_turns = {limit}\n"),
        )
        .await
        .unwrap();

        let server = async {
            for (index, (name, batch)) in turns.iter().take(limit).enumerate() {
                let response = tool_call(index, name, batch);
                let (_, body) = serve_model(&listener, response).await;

                if index > 0 {
                    let feedback = body["messages"].as_array().unwrap().last().unwrap();
                    assert_eq!(feedback["role"], "tool");
                    assert_eq!(feedback["tool_call_id"], format!("call-{}", index - 1));

                    let expected: &[&str] = match index {
                        1 => &[
                            "rule-1",
                            "rule-2",
                            "rule-3",
                            "(loop 0)",
                            "loop(Int)",
                            "End of selection.",
                        ],
                        2 => &[
                            "UNKNOWN",
                            "rule-1",
                            "(loop 0)",
                            "error: PENDING",
                            "Continue with UNKNOWN and PENDING targets",
                            "2 model turns",
                        ],
                        _ => &["batch is inductive"],
                    };

                    for fragment in expected {
                        assert!(
                            feedback["content"].to_string().contains(fragment),
                            "{feedback}"
                        );
                    }
                }
            }
        };

        let mut command = cli();

        command
            .current_dir(dir.path())
            .args(["verify", "--mode", "hybrid"])
            .arg(fixture("counter"));

        let (output, served) =
            tokio::join!(command.output(), timeout(Duration::from_secs(10), server));

        served.unwrap();
        let output = output.unwrap();

        if limit == 1 {
            assert_status(&output, "UNKNOWN");
        } else {
            assert_status(&output, "SAFE");
        }
    }
}

#[tokio::test]
async fn hybrid_returns_reachability_feedback_and_accepts_finish_unknown() {
    let dir = workspace().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();

    fs::write(
        dir.path().join("inductir.toml"),
        format!("[agent]\nprovider = 'openai-compatible'\nbase_url = 'http://{address}/v1'\nmodel = 'fixture-model'\n"),
    )
    .await
    .unwrap();

    let source = dir.path().join("reachable.smt2");
    let original = fs::read_to_string(fixture("counter")).await.unwrap();

    let multiple = original.replace("(> i 10)", "(> i 9)").replace(
        "(query error)",
        "(declare-rel safe ()) (query error) (query safe) (query safe)",
    );

    fs::write(&source, multiple).await.unwrap();

    let baseline = cli().arg("verify").arg(&source).output().await.unwrap();
    assert_status(&baseline, "UNKNOWN");
    assert!(String::from_utf8_lossy(&baseline.stderr).contains("Proved queries: 1/2"));

    let reason = "The counter reaches the error bound in the CHC.";

    let turns = [
        ("run_solver", json!({"lemmas": []})),
        (
            "run_solver",
            json!({"lemmas": [{"predicate_id": "loop", "expression": "(>= arg0 0)"}]}),
        ),
        (
            "run_solver",
            json!({"lemmas": [{"predicate_id": "loop", "expression": "false"}]}),
        ),
        ("finish_unknown", json!({"reason": " "})),
        ("finish_unknown", json!({"reason": reason})),
    ];

    let server = async {
        for (index, (name, args)) in turns.iter().enumerate() {
            let (_, body) = serve_model(&listener, tool_call(index, name, args)).await;
            let messages = body["messages"].as_array().unwrap();
            let feedback = messages.last().unwrap()["content"].to_string();

            if (1..=3).contains(&index) {
                for expected in [
                    "error: REACHABLE_IN_CHC",
                    "safe: PROVED",
                    "All targets are settled",
                ] {
                    assert!(feedback.contains(expected), "{feedback}");
                }
            }

            match index {
                1 | 2 => {
                    assert!(
                        feedback.contains("UNKNOWN: Error reachable in CHC"),
                        "{feedback}"
                    );
                    assert!(feedback.contains("Proved queries: 1/2"), "{feedback}");
                }
                3 => {
                    assert!(feedback.contains("rule-1"), "{feedback}");
                    assert!(feedback.contains("Proved queries: 1/2"), "{feedback}");
                }
                4 => assert!(feedback.contains("Supply a reason"), "{feedback}"),
                _ => {}
            }
        }
    };

    let mut command = cli();

    command
        .current_dir(dir.path())
        .args(["verify", "--mode", "hybrid", "-l", "info"])
        .arg(&source);

    let (output, served) = tokio::join!(command.output(), timeout(Duration::from_secs(10), server));
    served.unwrap();
    let output = output.unwrap();
    assert_status(&output, "UNKNOWN");
    assert!(String::from_utf8_lossy(&output.stderr).contains("Proved queries: 1/2"));
    assert!(String::from_utf8_lossy(&output.stderr).contains(reason));
}

#[tokio::test]
async fn hybrid_returns_unknown_when_the_model_exhausts_the_deadline() {
    let dir = workspace().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();

    fs::write(
        dir.path().join("inductir.toml"),
        format!("[agent]\nprovider = 'openai-compatible'\nbase_url = 'http://{address}/v1'\nmodel = 'fixture-model'\n"),
    )
    .await
    .unwrap();

    // Leave the connection unanswered until the shared deadline expires.
    let output = cli()
        .current_dir(dir.path())
        .args([
            "verify",
            "--mode",
            "hybrid",
            "--timeout-ms",
            "100",
            "-l",
            "info",
        ])
        .arg(fixture("counter"))
        .output()
        .await
        .unwrap();

    assert_status(&output, "UNKNOWN");
    assert!(String::from_utf8_lossy(&output.stderr).contains("Wall-clock budget exhausted"));
}

#[tokio::test]
async fn hybrid_requires_a_tool_call_for_a_verdict() {
    let dir = workspace().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}/v1", listener.local_addr().unwrap());

    fs::write(
        dir.path().join("inductir.toml"),
        format!("[agent]\nprovider = 'openai-compatible'\nbase_url = '{base_url}'\nmodel = 'fixture-model'\n"),
    )
    .await
    .unwrap();

    let response = json!({
        "id": "chatcmpl-fixture", "model": "fixture-model",
        "choices": [{"finish_reason": "stop", "message": {"role": "assistant", "content": "SAFE"}}]
    });

    let mut command = cli();

    command
        .current_dir(dir.path())
        .args(["verify", "--mode", "hybrid"])
        .arg(fixture("counter"));

    let server = timeout(Duration::from_secs(10), serve_model(&listener, response));
    let (output, request) = tokio::join!(command.output(), server);
    request.unwrap();
    assert_failure(&output.unwrap(), "Expected a tool call");
}

#[tokio::test]
async fn hybrid_rejects_missing_variables_and_invalid_config_values() {
    let dir = workspace().await;
    let source = fixture("counter");
    let config = dir.path().join("inductir.toml");

    fs::write(
        &config,
        "[agent]\nprovider = 'openai'\nbase_url = '$TEST_AGENT_BASE_URL'\nmodel = 'fixture-model'\napi_key = '${TEST_AGENT_KEY}'\nmax_turns = 0\n",
    )
    .await
    .unwrap();

    let mut command = cli();

    command
        .current_dir(dir.path())
        .args(["verify", "--mode", "hybrid"])
        .arg(&source)
        .env("TEST_AGENT_BASE_URL", "http://localhost/v1")
        .env_remove("TEST_AGENT_KEY");

    let output = command.output().await.unwrap();
    assert_failure(
        &output,
        "Cannot read environment variable \"TEST_AGENT_KEY\"",
    );

    let output = command
        .env("TEST_AGENT_BASE_URL", "ftp://localhost/v1")
        .env("TEST_AGENT_KEY", "   ")
        .output()
        .await
        .unwrap();

    assert_failure(&output, "base_url");
    assert_failure(&output, "api_key");
    assert_failure(&output, "max_turns");
}

fn tool_call(index: usize, name: &str, arguments: &Value) -> Value {
    json!({
        "id": format!("chat-{index}"), "model": "fixture-model",
        "choices": [{"finish_reason": "tool_calls", "message": {
            "role": "assistant", "tool_calls": [{"id": format!("call-{index}"), "type": "function",
                "function": {"name": name, "arguments": arguments.to_string()}
            }]
        }}]
    })
}

#[tokio::test]
#[ignore = "requires the default development shell with SeaHorn and LLVM 14"]
async fn hybrid_reads_counter_bitcode_through_separate_tools() {
    let dir = workspace().await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();

    fs::write(
        dir.path().join("inductir.toml"),
        format!("[agent]\nprovider = 'openai-compatible'\nbase_url = 'http://{address}/v1'\nmodel = 'fixture-model'\n"),
    )
    .await
    .unwrap();

    let server = async {
        let turns = [
            ("get_smt", json!({})),
            ("get_ir", json!({"functions": ["main"]})),
            ("run_solver", json!({"lemmas": []})),
        ];

        for (index, (name, args)) in turns.iter().enumerate() {
            let (_, body) = serve_model(&listener, tool_call(index, name, args)).await;
            let messages = body["messages"].as_array().unwrap();
            let content = messages.last().unwrap()["content"].to_string();

            match index {
                0 => {
                    assert!(content.contains("main"));
                    assert!(
                        content.contains("8 rules in the query dependency graph"),
                        "{content}"
                    );
                    assert!(!content.contains("define "));
                    assert!(!content.contains("(rule "));
                    assert!(
                        body["tools"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|tool| tool["function"]["name"] == "get_ir")
                    );
                }
                1 => {
                    assert!(content.contains("rule-12"));
                    assert!(content.contains("rule-5"));
                    assert!(!content.contains("rule-1 "));
                    assert!(content.contains("End of selection."));
                }
                _ => {
                    assert!(content.contains("define "));
                    assert!(content.contains("@main("));
                    assert!(!content.contains("declare "));
                }
            }
        }
    };

    let bitcode = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/counter/counter.bc");
    let mut command = cli();

    command
        .current_dir(dir.path())
        .args(["verify", "--mode", "hybrid"])
        .arg(bitcode);

    let (output, served) = tokio::join!(command.output(), timeout(Duration::from_secs(10), server));
    served.unwrap();
    assert_status(&output.unwrap(), "SAFE");
}

async fn serve_model(listener: &TcpListener, response: Value) -> (String, Value) {
    let (stream, _) = listener.accept().await.unwrap();
    let mut stream = BufReader::new(stream);
    let mut headers = String::new();

    loop {
        assert_ne!(stream.read_line(&mut headers).await.unwrap(), 0);

        if headers.ends_with("\r\n\r\n") {
            break;
        }
    }

    let length = header(&headers, "content-length").unwrap().parse().unwrap();
    let mut body = vec![0; length];
    stream.read_exact(&mut body).await.unwrap();

    let response = response.to_string();

    let reply = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",
        response.len()
    );

    stream.get_mut().write_all(reply.as_bytes()).await.unwrap();
    (headers, serde_json::from_slice(&body).unwrap())
}

fn header<'a>(headers: &'a str, name: &str) -> Option<&'a str> {
    headers.lines().find_map(|line| {
        let (field, value) = line.split_once(':')?;
        field.eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

#[tokio::test]
#[ignore = "requires the default development shell with SeaHorn and LLVM 14"]
async fn baseline_reports_reachable_error_from_raw_bitcode() {
    let dir = workspace().await;
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/counter/counter.c");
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

    let export = inductir_seahorn::SeaHorn::new("sea")
        .export_raw_bitcode(&raw, true, Duration::from_secs(10))
        .await
        .unwrap();

    assert!(export.llvm_ir.unwrap().contains("@main()"));
    assert!(export.smtlib.contains("(query main@verifier.error.split)"));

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

#[tokio::test]
#[ignore = "requires the default development shell with SeaHorn and LLVM 14"]
async fn null_check_verifies_only_the_selected_library_function() {
    let dir = workspace().await;
    let source = dir.path().join("library.c");
    let bitcode = dir.path().join("library.bc");

    fs::write(
        &source,
        "extern int external(int);\n\
         int guarded(volatile int *p) { return p ? external(*p) : 0; }\n\
         int pair(volatile int *p, volatile int *q) { return p ? *p + *q : 0; }\n\
         int unchecked(volatile int *p) { return *p; }\n\
         struct S { int first; int field; };\n\
         int guarded_field(struct S *p) { return p ? p->field : 0; }\n\
         int unchecked_field(struct S *p) { return p->field; }\n\
         void selected_store(int c, struct S *a, struct S *b) { (c ? a : b)->field = 42; }\n\
         int indirect(int **pp) { return pp ? **pp : 0; }\n",
    )
    .await
    .unwrap();

    let compiled = Command::new("clang")
        .args(["-O1", "-Xclang", "-disable-llvm-passes", "-emit-llvm", "-c"])
        .arg(&source)
        .arg("-o")
        .arg(&bitcode)
        .output()
        .await
        .unwrap();

    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );

    for (entry, status) in [
        ("guarded", "SAFE"),
        ("unchecked", "UNKNOWN"),
        ("pair", "UNKNOWN"),
        ("guarded_field", "SAFE"),
        ("unchecked_field", "UNKNOWN"),
        ("selected_store", "UNKNOWN"),
        ("indirect", "UNKNOWN"),
    ] {
        let output = cli()
            .args(["verify", "--null-check", "--entry", entry, "-l", "debug"])
            .arg(&bitcode)
            .output()
            .await
            .unwrap();

        assert_status(&output, status);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("null dereference checks"), "{stderr}");

        if entry == "pair" {
            assert!(stderr.contains("Proved queries: 1/2"), "{stderr}");
        }

        if status == "UNKNOWN" {
            assert!(stderr.contains("answer=Sat"), "{stderr}");
        }
    }

    for entry in ["missing", "external"] {
        let output = cli()
            .args(["verify", "--entry", entry])
            .arg(&bitcode)
            .output()
            .await
            .unwrap();

        assert_failure(&output, "No defined LLVM function");
    }

    let checks = inductir_seahorn::Checks {
        null_check: true,
        ..Default::default()
    };

    let export = inductir_seahorn::SeaHorn::new("sea")
        .with_frontend(Some("guarded".into()), checks)
        .export_raw_bitcode(&bitcode, true, Duration::from_secs(10))
        .await
        .unwrap();

    assert!(export.llvm_ir.as_deref().unwrap().contains("@main"));
    let (problem, _) = inductir_verifier::Problem::from_seahorn("library", export).unwrap();
    let task = problem.task();
    assert_eq!(task.entry_point.as_deref(), Some("guarded"));
    assert!(
        task.frontend_command
            .iter()
            .any(|arg| arg == "--entry=guarded")
    );
    assert_eq!(task.additional_frontend_commands[0][1], "struct-field-null");
    assert_eq!(task.additional_frontend_commands[1][1], "ndc-inst");

    let with_main =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/counter/counter.bc");

    let output = cli()
        .args(["verify", "--entry", "guarded", "--null-check"])
        .arg(with_main)
        .output()
        .await
        .unwrap();

    assert_failure(&output, "already contains main");
}

#[tokio::test]
#[ignore = "requires the default development shell with SeaHorn and LLVM 14"]
async fn bounds_check_verifies_array_reads_and_writes() {
    let dir = workspace().await;
    let source = dir.path().join("array.c");
    let bitcode = dir.path().join("array.bc");

    fs::write(
        &source,
        r#"static volatile int values[4];
           int guarded(int i) { return i >= 0 && i < 4 ? values[i] : 0; }
           int missing_lower_bound(int i) { return i < 4 ? values[i] : 0; }
           void missing_upper_bound(int i) { if (i >= 0) values[i] = 1; }"#,
    )
    .await
    .unwrap();

    let compiled = Command::new("clang")
        .args(["-O1", "-Xclang", "-disable-llvm-passes", "-emit-llvm", "-c"])
        .arg(&source)
        .arg("-o")
        .arg(&bitcode)
        .output()
        .await
        .unwrap();

    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );

    for (entry, flags, status) in [
        ("guarded", vec!["--bounds-check"], "SAFE"),
        ("missing_lower_bound", vec!["--bounds-check"], "UNKNOWN"),
        ("missing_upper_bound", vec!["--bounds-check"], "UNKNOWN"),
        (
            "missing_upper_bound",
            vec!["--null-check", "--bounds-check"],
            "UNKNOWN",
        ),
    ] {
        let output = cli()
            .args(["verify", "--entry", entry, "-l", "debug"])
            .args(flags)
            .arg(&bitcode)
            .output()
            .await
            .unwrap();

        assert_status(&output, status);

        if status == "UNKNOWN" {
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(stderr.contains("answer=Sat"), "{stderr}");
        }
    }
}

#[tokio::test]
async fn frontend_options_require_bitcode() {
    for flags in [
        vec!["--entry", "main"],
        vec!["--null-check"],
        vec!["--bounds-check"],
    ] {
        let output = cli()
            .arg("verify")
            .args(flags)
            .arg(fixture("counter"))
            .output()
            .await
            .unwrap();

        assert_failure(&output, "require a .bc file");
    }
}
