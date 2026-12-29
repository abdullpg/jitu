use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{json, Value};

use crate::common::tmp;

fn session(dir: &Path, lines: &[&str]) -> Vec<Value> {
    session_args(dir, &["mcp"], lines)
}

fn session_args(dir: &Path, args: &[&str], lines: &[&str]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_jt"))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        for line in lines {
            writeln!(stdin, "{line}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).unwrap();
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn call(id: u32, name: &str, args: Value) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/call",
        "params": { "name": name, "arguments": args }
    })
    .to_string()
}

fn text(response: &Value) -> String {
    response["result"]["content"][0]["text"].as_str().unwrap().to_string()
}

fn code(response: &Value) -> i64 {
    response["error"]["code"].as_i64().unwrap()
}

#[test]
fn initialize_and_list_tools() {
    let d = tmp(&[]);
    let init = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": { "name": "t", "version": "1" }
        }
    })
    .to_string();
    let note = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    let list = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
    let ping = r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#;
    let res = session(d.path(), &[&init, note, list, ping]);
    assert_eq!(res.len(), 3, "a notification gets no reply");
    assert_eq!(res[0]["id"], 1);
    assert_eq!(res[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(res[0]["result"]["serverInfo"]["name"], "jitu");
    assert!(res[0]["result"]["capabilities"]["tools"].is_object(), "{:?}", res[0]);
    let tools = res[1]["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    for want in [
        "ls", "find", "has", "grep", "read", "diff", "wc", "info", "size", "ps", "sys", "cp", "mv",
        "mkdir", "rm", "kill", "up", "sub", "edit", "run",
    ] {
        assert!(names.contains(&want), "missing tool {want}");
    }
    for tool in tools {
        assert_eq!(tool["inputSchema"]["type"], "object", "{tool}");
        assert_eq!(tool["inputSchema"]["properties"]["root"]["type"], "string", "{tool}");
        assert!(tool["description"].as_str().is_some_and(|d| !d.is_empty()));
    }
    assert_eq!(res[2]["result"], json!({}));
}

#[test]
fn tools_call_runs_jt_commands() {
    let d = tmp(&[
        ("a.txt", b"hit one\nnope\n"),
        ("b.txt", b"hit one\nnope\n"),
        ("c.txt", b"hit two\nnope\n"),
    ]);
    let grep = call(1, "grep", json!({ "pattern": "hit" }));
    let read = call(2, "read", json!({ "targets": ["a.txt:1"] }));
    let same = call(3, "diff", json!({ "old": "a.txt", "new": "b.txt" }));
    let differ = call(4, "diff", json!({ "old": "a.txt", "new": "c.txt" }));
    let missing = call(5, "grep", json!({}));
    let unknown = call(6, "nope", json!({}));
    let method = r#"{"jsonrpc":"2.0","id":7,"method":"nope"}"#;
    let res = session(d.path(), &[&grep, &read, &same, &differ, &missing, &unknown, method]);

    assert_eq!(text(&res[0]), "a.txt:1: hit one\nb.txt:1: hit one\nc.txt:1: hit two");
    assert_eq!(res[0]["result"]["isError"], false);
    assert_eq!(text(&res[1]), "1: hit one");
    assert_eq!(
        text(&res[2]),
        "(exit 1, no output)",
        "equal files: no output, not a protocol error"
    );
    assert_eq!(res[2]["result"]["isError"], false);
    assert_eq!(res[3]["result"]["isError"], false);
    assert!(text(&res[3]).contains("-hit one") && text(&res[3]).contains("+hit two"));
    assert_eq!(code(&res[4]), -32602, "missing argument");
    assert_eq!(code(&res[5]), -32602, "unknown tool");
    assert_eq!(code(&res[6]), -32601, "unknown method");
}

#[test]
fn root_argument_scopes_paths() {
    let d = tmp(&[("sub/inside.txt", b"marker\n"), ("outside.txt", b"marker\n")]);
    let grep = call(1, "grep", json!({ "pattern": "marker", "root": "sub" }));
    let res = session(d.path(), &[&grep]);
    assert_eq!(text(&res[0]), "inside.txt:1: marker");
    assert_eq!(res[0]["result"]["isError"], false);
}

#[test]
fn write_tools_preview_until_write_is_true() {
    let d = tmp(&[("a.txt", b"old\n"), ("keep.txt", b"1")]);
    let rm_preview = call(1, "rm", json!({ "paths": ["keep.txt"] }));
    let rm_write = call(2, "rm", json!({ "paths": ["keep.txt"], "write": true }));
    let sub_preview = call(3, "sub", json!({ "old": "old", "new": "new", "path": "a.txt" }));
    let sub_write = call(
        4,
        "sub",
        json!({ "old": "old", "new": "new", "path": "a.txt", "write": true, "expect": 1 }),
    );
    let edit_preview =
        call(5, "edit", json!({ "file": "a.txt", "blocks": "@@old\nnew\n@@new\nnewer\n@@end\n" }));
    let edit_write = call(
        6,
        "edit",
        json!({
            "file": "a.txt",
            "blocks": "@@old\nnew\n@@new\nnewer\n@@end\n",
            "write": true
        }),
    );
    let mv = call(7, "mv", json!({ "from": "a.txt", "to": "b.txt" }));
    let res = session(
        d.path(),
        &[&rm_preview, &rm_write, &sub_preview, &sub_write, &edit_preview, &edit_write],
    );

    assert!(text(&res[0]).contains("--write"), "{}", text(&res[0]));
    assert!(text(&res[1]).contains("removed keep.txt"), "{}", text(&res[1]));
    assert!(!d.path().join("keep.txt").exists());
    assert!(text(&res[2]).contains("Add --write"), "{}", text(&res[2]));
    assert!(text(&res[3]).contains("1 replaced in 1 files"), "{}", text(&res[3]));
    assert!(text(&res[4]).contains("Add --write"), "{}", text(&res[4]));
    assert!(text(&res[5]).contains("1 blocks applied"), "{}", text(&res[5]));
    assert_eq!(std::fs::read(d.path().join("a.txt")).unwrap(), b"newer\n");

    let res = session(d.path(), &[&mv]);
    assert_eq!(text(&res[0]), "moved a.txt to b.txt");
    assert_eq!(std::fs::read(d.path().join("b.txt")).unwrap(), b"newer\n");
    assert!(!d.path().join("a.txt").exists());
}

#[test]
fn run_tool_passes_exit_code_and_arguments() {
    let d = tmp(&[("o", b"hello\n")]);
    let exe = env!("CARGO_BIN_EXE_jt");
    let ok = call(1, "run", json!({ "command": [exe, "read", "o"] }));
    let fail = call(2, "run", json!({ "command": [exe, "read", "nope"] }));
    let res = session(d.path(), &[&ok, &fail]);

    let first = text(&res[0]);
    assert!(first.starts_with("exit 0 |") && first.contains("1: hello"), "{first}");
    assert_eq!(res[0]["result"]["isError"], false);
    let second = text(&res[1]);
    assert!(second.contains("exit 3 |") && second.contains("error[NOT_FOUND]"), "{second}");
    // The program failed, but the tool call itself worked.
    assert_eq!(res[1]["result"]["isError"], false);
}

#[test]
fn malformed_input_gets_jsonrpc_errors() {
    let d = tmp(&[]);
    let res = session(d.path(), &["not json", r#"{"jsonrpc":"2.0","id":1}"#]);
    assert_eq!(code(&res[0]), -32700);
    assert_eq!(res[0]["id"], Value::Null);
    assert_eq!(code(&res[1]), -32600);
}

#[test]
fn server_root_is_a_base_for_tool_roots() {
    let d = tmp(&[("sub/inner/a.txt", b"marker\n"), ("sub/b.txt", b"marker\n")]);
    let nested = call(1, "grep", json!({ "pattern": "marker", "root": "inner" }));
    let all = call(2, "grep", json!({ "pattern": "marker" }));
    let res = session_args(d.path(), &["--root", "sub", "mcp"], &[&nested, &all]);
    assert_eq!(text(&res[0]), "a.txt:1: marker");
    assert!(text(&res[1]).contains("b.txt:1: marker"), "{}", text(&res[1]));
    assert_eq!(res[1]["result"]["isError"], false);
}

#[test]
fn cli_errors_are_tool_errors() {
    let d = tmp(&[]);
    let missing = call(1, "read", json!({ "targets": ["nope"] }));
    let res = session(d.path(), &[&missing]);
    assert_eq!(res[0]["result"]["isError"], true);
    assert!(text(&res[0]).contains("error[NOT_FOUND]"), "{}", text(&res[0]));
}
