//! End-to-end stdio smoke test.
//!
//! Spawns the built `bwoc-mcp` binary with a *stub* `bwoc` on the shell-out
//! path (so no real workspace/LLM is needed), drives it with newline-delimited
//! JSON-RPC over stdio, and asserts the MCP handshake, the read path, and a
//! posture gate refusal.
//!
//! Unix-only: the stub `bwoc` is a POSIX `/bin/sh` script. On Windows the build
//! is still verified by CI; these behavioural tests just compile to nothing.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

/// Write a stub `bwoc` script into `dir` that answers the verbs the test hits.
fn write_stub_bwoc(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("bwoc");
    std::fs::write(
        &path,
        r#"#!/bin/sh
# Minimal stub: route by first arg. Ignores the trailing --json the server adds.
case "$1" in
  list) echo '{"agents":[{"id":"agent-test","status":"active","role":"tester"}]}' ;;
  send) shift; [ "$1" = -- ] && echo "sent to $2" ;;
  *)    echo '{}' ;;
esac
"#,
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    path
}

/// Run the server with the given extra args, feeding `requests` (one JSON-RPC
/// object per line) and returning every JSON-RPC object it writes back.
fn drive(extra_args: &[&str], requests: &[&str]) -> Vec<serde_json::Value> {
    let tmp = tempfile::tempdir().unwrap();
    let stub = write_stub_bwoc(tmp.path());

    let mut child = Command::new(env!("CARGO_BIN_EXE_bwoc-mcp"))
        .arg("--workspace")
        .arg(tmp.path())
        .env("BWOC_BIN", &stub)
        .env("BWOC_MCP_TOKEN", "synthetic")
        .args(extra_args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn bwoc-mcp");

    {
        let mut stdin = child.stdin.take().unwrap();
        for r in requests {
            writeln!(stdin, "{r}").unwrap();
        }
        // Drop stdin → EOF → server flushes responses and exits.
    }

    let stdout = child.stdout.take().unwrap();
    let mut out = Vec::new();
    for line in BufReader::new(stdout).lines() {
        let line = line.unwrap();
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) {
            out.push(v);
        }
    }
    let _ = child.wait();
    out
}

const INIT: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}"#;
const INITED: &str = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;

fn by_id(msgs: &[serde_json::Value], id: i64) -> Option<&serde_json::Value> {
    msgs.iter()
        .find(|m| m.get("id").and_then(|v| v.as_i64()) == Some(id))
}

#[test]
fn handshake_reports_bwoc_mcp_identity() {
    let msgs = drive(&[], &[INIT, INITED]);
    let init = by_id(&msgs, 1).expect("initialize response");
    let si = &init["result"]["serverInfo"];
    assert_eq!(si["name"], "bwoc-mcp");
    assert_eq!(si["version"], env!("CARGO_PKG_VERSION"));
}

#[test]
fn tools_list_exposes_full_catalog() {
    let list = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
    let msgs = drive(&[], &[INIT, INITED, list]);
    let tools = by_id(&msgs, 2).unwrap()["result"]["tools"]
        .as_array()
        .unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    // A representative cross-section of every tier must be present.
    for expected in [
        "bwoc_ping",
        "bwoc_list",
        "bwoc_send",
        "bwoc_task_add",
        "bwoc_run",
        "bwoc_retire",
    ] {
        assert!(names.contains(&expected), "missing tool {expected}");
    }
    assert!(
        names.len() >= 20,
        "expected the full catalog, got {}",
        names.len()
    );
}

#[test]
fn read_tool_is_ungated_and_returns_data() {
    let call = r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"bwoc_list","arguments":{}}}"#;
    let msgs = drive(&[], &[INIT, INITED, call]);
    let res = by_id(&msgs, 3).unwrap();
    let text = res["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("agent-test"),
        "stub list output not surfaced: {text}"
    );
}

#[test]
fn write_tool_is_refused_without_allow_write() {
    let call = r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"bwoc_send","arguments":{"agent":"x","message":"hi"}}}"#;
    let msgs = drive(&[], &[INIT, INITED, call]);
    let res = by_id(&msgs, 4).unwrap();
    let err = res
        .get("error")
        .or_else(|| res["result"].get("isError").map(|_| &res["result"]));
    assert!(err.is_some(), "expected refusal, got {res}");
    let blob = res.to_string();
    assert!(
        blob.contains("--allow-write"),
        "refusal should name the flag: {blob}"
    );
}

#[test]
fn resources_are_listed() {
    let list = r#"{"jsonrpc":"2.0","id":6,"method":"resources/list"}"#;
    let msgs = drive(&[], &[INIT, INITED, list]);
    let uris: Vec<String> = by_id(&msgs, 6).unwrap()["result"]["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["uri"].as_str().unwrap().to_string())
        .collect();
    assert!(uris.iter().any(|u| u == "bwoc://agents"), "got {uris:?}");
}

#[test]
fn delegate_prompt_interpolates_args() {
    let get = r#"{"jsonrpc":"2.0","id":7,"method":"prompts/get","params":{"name":"delegate","arguments":{"agent":"yudi","task":"audit X"}}}"#;
    let msgs = drive(&[], &[INIT, INITED, get]);
    let text = by_id(&msgs, 7).unwrap()["result"]["messages"][0]["content"]["text"]
        .as_str()
        .unwrap();
    assert!(
        text.contains("yudi") && text.contains("audit X"),
        "got {text}"
    );
}

#[test]
fn write_tool_runs_with_allow_write() {
    let call = r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"bwoc_send","arguments":{"agent":"yudi","message":"hi"}}}"#;
    let msgs = drive(&["--allow-write"], &[INIT, INITED, call]);
    let res = by_id(&msgs, 5).unwrap();
    let text = res["result"]["content"][0]["text"].as_str().unwrap_or("");
    assert!(
        text.contains("sent to yudi"),
        "stub send output not surfaced: {res}"
    );
}

/// A stub that answers with its own argv, one JSON string per argument.
fn argv_stub() -> (tempfile::TempDir, String) {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("argv");
    std::fs::write(
        &path,
        "#!/bin/sh\nprintf '['; s=\nfor a do printf '%s\"%s\"' \"$s\" \"$a\"; s=,; done\nprintf ']'\n",
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    let bin = path.to_str().unwrap().to_string();
    (dir, bin)
}

const ALL_TIERS: [&str; 3] = ["--allow-write", "--allow-exec", "--allow-dangerous"];

/// Call one tool against the argv stub.
fn call_argv(tool: &str, arguments: serde_json::Value) -> serde_json::Value {
    let (_dir, bin) = argv_stub();
    let call = serde_json::json!({
        "jsonrpc": "2.0", "id": 9, "method": "tools/call",
        "params": {"name": tool, "arguments": arguments}
    })
    .to_string();
    let mut extra = vec!["--bwoc-bin", bin.as_str()];
    extra.extend(ALL_TIERS);
    let msgs = drive(&extra, &[INIT, INITED, &call]);
    by_id(&msgs, 9).expect("tool response").clone()
}

/// Every string argument of every tool, sent as an option: it must be refused,
/// or reach `bwoc` after `--` or inside one `--option=value` token. Walks
/// `tools/list`, so a new tool is covered without editing this test.
#[test]
fn no_tool_argument_reaches_bwoc_as_an_option() {
    const EVIL: &str = "--workspace=/other";
    let list = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
    let msgs = drive(&[], &[INIT, INITED, list]);
    let tools = by_id(&msgs, 2).unwrap()["result"]["tools"]
        .as_array()
        .unwrap()
        .clone();
    let (mut refused, mut contained) = (0, 0);
    for tool in &tools {
        let name = tool["name"].as_str().unwrap();
        let Some(props) = tool["inputSchema"]["properties"].as_object() else {
            continue;
        };
        let strings: Vec<&String> = props
            .iter()
            .filter(|(_, p)| p["type"].to_string().contains("string"))
            .map(|(k, _)| k)
            .collect();
        for target in &strings {
            let args: serde_json::Map<_, _> = strings
                .iter()
                .map(|k| {
                    let v = if k == target { EVIL } else { "x" };
                    (k.to_string(), v.into())
                })
                .collect();
            let res = call_argv(name, args.into());
            if let Some(err) = res.get("error") {
                let msg = err["message"].as_str().unwrap();
                assert!(msg.contains("cannot start with"), "{name}.{target}: {msg}");
                refused += 1;
                continue;
            }
            let text = res["result"]["content"][0]["text"].as_str().unwrap();
            let argv: Vec<String> = serde_json::from_str(text).unwrap();
            assert!(
                argv.iter().any(|a| a.contains(EVIL)),
                "{name}.{target} never reached bwoc: {argv:?}"
            );
            let options = argv.split(|a| a == "--").next().unwrap();
            assert!(
                !options.iter().any(|a| a == EVIL),
                "{name}.{target} is read as an option: {argv:?}"
            );
            contained += 1;
        }
    }
    assert!(
        refused >= 16 && contained >= 4,
        "refused {refused}, contained {contained}"
    );
}

/// `bwoc run` passes the task on to the backend CLI, where `--` from here no
/// longer helps, so containing it in `--task=` is not enough.
#[test]
fn run_task_cannot_be_a_backend_flag() {
    let res = call_argv(
        "bwoc_run",
        serde_json::json!({"agent": "x", "task": "--some-backend-flag"}),
    );
    let msg = res["error"]["message"].as_str().unwrap();
    assert!(msg.contains("`task` cannot start with"), "{msg}");
}

#[test]
fn names_cannot_be_paths() {
    for bad in ["../x", "/abs/x", "a/b", "a\\b", ".."] {
        let res = call_argv(
            "bwoc_team_create",
            serde_json::json!({"team": bad, "members": "x"}),
        );
        let msg = res["error"]["message"].as_str().unwrap_or_default();
        assert!(msg.contains("not a path"), "{bad}: {res}");
    }
}

#[test]
fn names_may_contain_a_colon() {
    let res = call_argv("bwoc_memory_show", serde_json::json!({"name": "adr:001"}));
    let text = res["result"]["content"][0]["text"].as_str().unwrap();
    let argv: Vec<String> = serde_json::from_str(text).unwrap();
    assert_eq!(argv.last().unwrap(), "adr:001");
}

#[test]
fn task_ids_may_contain_a_slash() {
    let res = call_argv(
        "bwoc_task_claim",
        serde_json::json!({"team": "t", "task": "feat/login", "agent": "x"}),
    );
    let text = res["result"]["content"][0]["text"].as_str().unwrap();
    let argv: Vec<String> = serde_json::from_str(text).unwrap();
    assert_eq!(argv[argv.len() - 2..], ["t", "feat/login"]);
}

#[test]
fn free_text_may_start_with_a_dash() {
    let res = call_argv(
        "bwoc_memory_put",
        serde_json::json!({"name": "list", "content": "- item"}),
    );
    let text = res["result"]["content"][0]["text"].as_str().unwrap();
    let argv: Vec<String> = serde_json::from_str(text).unwrap();
    assert_eq!(argv, ["memory", "put", "--", "list", "- item"]);
}

#[test]
fn http_token_is_not_passed_to_bwoc() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let stub = dir.path().join("bwoc");
    // Reports only whether each variable is set. `drive` sets the token.
    std::fs::write(
        &stub,
        r#"#!/bin/sh
echo "{\"token\":\"${BWOC_MCP_TOKEN+set}\",\"workspace\":\"${BWOC_WORKSPACE+set}\"}"
"#,
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();

    let call = r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"bwoc_list","arguments":{}}}"#;
    let msgs = drive(
        &["--bwoc-bin", stub.to_str().unwrap()],
        &[INIT, INITED, call],
    );
    let res = by_id(&msgs, 3).unwrap();
    let text = res["result"]["content"][0]["text"].as_str().unwrap();
    let env: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(env["workspace"], "set", "{text}");
    assert_eq!(env["token"], "", "{text}");
}

#[test]
fn help_does_not_print_the_http_token() {
    let out = Command::new(env!("CARGO_BIN_EXE_bwoc-mcp"))
        .arg("--help")
        .env("BWOC_MCP_TOKEN", "synthetic-value")
        .output()
        .unwrap();
    let help = String::from_utf8(out.stdout).unwrap();
    assert!(help.contains("BWOC_MCP_TOKEN"), "{help}");
    assert!(!help.contains("synthetic-value"), "{help}");
}
