//! MCP server on stdin/stdout. Every tool runs the matching `jt` command in a
//! child process, so the CLI stays the single source of truth for behaviour.
use std::io::{BufRead, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{json, Map, Value};

use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {}

const VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

fn s(description: &str) -> Value {
    json!({ "type": "string", "description": description })
}

fn b(description: &str) -> Value {
    json!({ "type": "boolean", "description": description })
}

fn i(description: &str) -> Value {
    json!({ "type": "integer", "description": description })
}

fn a(items: Value, description: &str) -> Value {
    json!({ "type": "array", "items": items, "description": description })
}

fn e(values: &[&str], description: &str) -> Value {
    json!({ "type": "string", "enum": values, "description": description })
}

fn obj(pairs: Vec<(&str, Value)>) -> Map<String, Value> {
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn tool(
    name: &str,
    description: &str,
    read_only: bool,
    mut props: Map<String, Value>,
    required: &[&str],
) -> Value {
    props.insert(
        "root".into(),
        s("Base directory for paths (default: the server's working directory)"),
    );
    props.insert("limit".into(), i("Maximum number of output lines (default 100)"));
    props.insert("offset".into(), i("Skip this many output lines"));
    json!({
        "name": name,
        "description": description,
        "inputSchema": { "type": "object", "properties": props, "required": required },
        "annotations": { "readOnlyHint": read_only }
    })
}

fn tools() -> Vec<Value> {
    let strings = || a(s("A path or name"), "List of strings");
    vec![
        tool(
            "ls",
            "Directory tree, depth 2 by default. Respects .gitignore.",
            true,
            obj(vec![
                ("dir", s("Directory (default '.')")),
                ("depth", i("Tree depth")),
                ("all", b("Include hidden and ignored files")),
            ]),
            &[],
        ),
        tool(
            "find",
            "Find files or folders by glob. A glob without '/' matches names; with '/' it matches paths.",
            true,
            obj(vec![
                ("glob", s("Name or path glob, for example *.rs or src/**/*.ts")),
                ("dir", s("Directory to search (default '.')")),
                ("type", e(&["f", "d"], "f = files, d = directories")),
            ]),
            &["glob"],
        ),
        tool(
            "has",
            "Check whether programs (on PATH) or files exist. Never reads contents. Exit 1 when missing.",
            true,
            obj(vec![("names", a(s("Program or path"), "Items to check"))]),
            &["names"],
        ),
        tool(
            "grep",
            "Search file contents. Literal text unless regex=true; skips ignored files. Returns path:line: text.",
            true,
            obj(vec![
                ("pattern", s("Text or regex to search for")),
                ("paths", strings()),
                ("regex", b("Treat pattern as a Rust regex")),
                ("ignore_case", b("Case-insensitive search")),
                ("context", i("Context lines above and below each match")),
                ("files", b("Only list file names with a match")),
                ("glob", s("Only search files matching this glob")),
                ("exclude", a(s("Glob to skip"), "Globs to skip; folders and files")),
            ]),
            &["pattern"],
        ),
        tool(
            "read",
            "Read numbered lines from one or more files. Targets may be file, file:12 or file:12-40.",
            true,
            obj(vec![
                ("targets", a(s("file, file:12 or file:12-40"), "Files to read")),
                ("tail", i("Only the last N lines of each file")),
            ]),
            &["targets"],
        ),
        tool(
            "diff",
            "Unified diff between two text files. Exit 1 with no output when they are equal.",
            true,
            obj(vec![
                ("old", s("Old file")),
                ("new", s("New file")),
                ("context", i("Context lines around changes (default 3)")),
            ]),
            &["old", "new"],
        ),
        tool(
            "wc",
            "Count lines and bytes per file, plus a total.",
            true,
            obj(vec![("paths", a(s("File or directory"), "Files or directories"))]),
            &["paths"],
        ),
        tool(
            "info",
            "Describe files: text or binary, encoding, line endings, lines, size.",
            true,
            obj(vec![("files", a(s("File path"), "Files to describe"))]),
            &["files"],
        ),
        tool(
            "size",
            "Bytes per entry in a directory, biggest first.",
            true,
            obj(vec![("dir", s("Directory (default '.')"))]),
            &[],
        ),
        tool(
            "ps",
            "List processes: pid, memory, CPU seconds, name. Biggest first.",
            true,
            obj(vec![
                ("name", s("Only names containing this text (any case)")),
                ("sort", e(&["mem", "cpu"], "mem = memory now, cpu = CPU seconds used")),
            ]),
            &[],
        ),
        tool("sys", "Machine summary: OS, CPUs, free RAM, GPU.", true, obj(vec![]), &[]),
        tool(
            "cp",
            "Copy files or directories. Never overwrites an existing file unless force=true.",
            false,
            obj(vec![
                ("from", s("Source path")),
                ("to", s("Destination path; an existing directory receives the source")),
                ("recursive", b("Copy a directory and its contents")),
                ("force", b("Overwrite existing files")),
            ]),
            &["from", "to"],
        ),
        tool(
            "mv",
            "Move or rename a file or directory. An existing directory receives the source; never overwrites unless force=true.",
            false,
            obj(vec![
                ("from", s("Source path")),
                ("to", s("Destination path")),
                ("force", b("Overwrite an existing destination file")),
            ]),
            &["from", "to"],
        ),
        tool(
            "mkdir",
            "Make directories, parents included.",
            false,
            obj(vec![("paths", a(s("Directory path"), "Directories to create"))]),
            &["paths"],
        ),
        tool(
            "rm",
            "Remove files or directories. Only previews unless write=true; directories need recursive=true.",
            false,
            obj(vec![
                ("paths", a(s("Path"), "Files or directories to remove")),
                ("recursive", b("Remove directories and their contents")),
                ("write", b("Actually remove; without it only previews")),
            ]),
            &["paths"],
        ),
        tool(
            "kill",
            "Stop processes by pid (see the ps tool). Only previews unless write=true.",
            false,
            obj(vec![
                ("pids", a(i("Process id"), "Process ids to stop")),
                ("write", b("Actually kill; without it only previews")),
                ("force", b("Use SIGKILL; Windows always forces")),
            ]),
            &["pids"],
        ),
        tool(
            "up",
            "List outdated packages (winget, brew, apt, dnf), or upgrade the named ones when write=true.",
            false,
            obj(vec![
                ("names", a(s("Package name"), "Packages to upgrade; omit to list")),
                ("write", b("Actually upgrade; without it only shows the command")),
            ]),
            &[],
        ),
        tool(
            "sub",
            "Replace text in files. Previews a diff unless write=true. Literal unless regex=true.",
            false,
            obj(vec![
                ("old", s("Text to find; include \\n for multiple lines")),
                ("new", s("Replacement text; $1 or ${1} for regex groups, $$ for a literal $")),
                ("path", s("File or directory to change")),
                ("regex", b("Treat old as a Rust regex")),
                ("write", b("Apply the change; without it only previews")),
                ("expect", i("Refuse unless there are exactly N matches")),
                ("glob", s("Only files matching this glob")),
            ]),
            &["old", "new", "path"],
        ),
        tool(
            "edit",
            "Apply several exact, line-based edits to one file, all or nothing. Previews unless write=true. blocks format: lines '@@old', old lines, '@@new', new lines, '@@end'; repeatable.",
            false,
            obj(vec![
                ("file", s("File to change")),
                ("blocks", s("Edit blocks: @@old ... @@new ... @@end, repeatable")),
                ("write", b("Apply the change; without it only previews")),
            ]),
            &["file", "blocks"],
        ),
        tool(
            "run",
            "Run a program with arguments and show only errors, warnings and the last lines. Returns the program's exit code.",
            false,
            obj(vec![
                ("command", a(s("Program or argument"), "Program followed by its arguments")),
                ("tail", i("Lines to keep from the end (default 20)")),
                ("timeout", i("Stop the program and its children after this many seconds")),
                ("env", a(s("NAME=value"), "Environment variables to set")),
            ]),
            &["command"],
        ),
    ]
}

fn get<'a>(args: &'a Value, key: &str) -> Option<&'a Value> {
    args.get(key).filter(|v| !v.is_null())
}

fn text(args: &Value, key: &str) -> Result<Option<String>, String> {
    match get(args, key) {
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(format!("{key} must be a string")),
    }
}

fn need(args: &Value, key: &str) -> Result<String, String> {
    text(args, key)?.ok_or_else(|| format!("missing argument: {key}"))
}

fn flag(args: &Value, key: &str) -> Result<bool, String> {
    match get(args, key) {
        None => Ok(false),
        Some(Value::Bool(value)) => Ok(*value),
        Some(_) => Err(format!("{key} must be a boolean")),
    }
}

fn uint(args: &Value, key: &str) -> Result<Option<String>, String> {
    match get(args, key) {
        None => Ok(None),
        Some(Value::Number(n)) if n.as_u64().is_some() => Ok(Some(n.to_string())),
        Some(_) => Err(format!("{key} must be a whole number")),
    }
}

fn texts(args: &Value, key: &str, required: bool) -> Result<Vec<String>, String> {
    let bad = || format!("{key} must be an array of strings");
    match get(args, key) {
        None if required => Err(format!("missing argument: {key}")),
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => {
            items.iter().map(|v| v.as_str().map(str::to_string).ok_or_else(bad)).collect()
        }
        Some(_) => Err(bad()),
    }
}

fn pids(args: &Value, key: &str) -> Result<Vec<String>, String> {
    let bad = || format!("{key} must be an array of positive whole numbers");
    match get(args, key) {
        None => Err(format!("missing argument: {key}")),
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| {
                v.as_u64()
                    .filter(|n| *n > 0 && *n <= u64::from(u32::MAX))
                    .map(|n| n.to_string())
                    .ok_or_else(bad)
            })
            .collect(),
        Some(_) => Err(bad()),
    }
}

fn add_opt(flags: &mut Vec<String>, flag: &str, value: Option<String>) {
    if let Some(value) = value {
        flags.push(flag.to_string());
        flags.push(value);
    }
}

fn flag_if(flags: &mut Vec<String>, args: &Value, key: &str, flag: &str) -> Result<(), String> {
    if self::flag(args, key)? {
        flags.push(flag.to_string());
    }
    Ok(())
}

fn globals(args: &Value, command: &str) -> Result<Vec<String>, String> {
    let mut out = vec![command.to_string()];
    add_opt(&mut out, "--root", text(args, "root")?);
    add_opt(&mut out, "--limit", uint(args, "limit")?);
    add_opt(&mut out, "--offset", uint(args, "offset")?);
    Ok(out)
}

/// CLI arguments for a tool call; unknown tools and bad arguments are errors.
fn build(name: &str, args: &Value) -> Result<Vec<String>, String> {
    let mut cmd = globals(args, name)?;
    let (mut flags, mut pos): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    match name {
        "ls" => {
            pos.extend(text(args, "dir")?);
            add_opt(&mut flags, "--depth", uint(args, "depth")?);
            flag_if(&mut flags, args, "all", "--all")?;
        }
        "find" => {
            add_opt(&mut flags, "--type", text(args, "type")?);
            pos.push(need(args, "glob")?);
            pos.extend(text(args, "dir")?);
        }
        "has" => pos.extend(texts(args, "names", true)?),
        "grep" => {
            flag_if(&mut flags, args, "regex", "--regex")?;
            flag_if(&mut flags, args, "ignore_case", "--ignore-case")?;
            add_opt(&mut flags, "--context", uint(args, "context")?);
            flag_if(&mut flags, args, "files", "--files")?;
            add_opt(&mut flags, "--glob", text(args, "glob")?);
            for g in texts(args, "exclude", false)? {
                flags.push("--exclude".into());
                flags.push(g);
            }
            pos.push(need(args, "pattern")?);
            pos.extend(texts(args, "paths", false)?);
        }
        "read" => {
            add_opt(&mut flags, "--tail", uint(args, "tail")?);
            pos.extend(texts(args, "targets", true)?);
        }
        "diff" => {
            add_opt(&mut flags, "--context", uint(args, "context")?);
            pos.push(need(args, "old")?);
            pos.push(need(args, "new")?);
        }
        "edit" => {
            flag_if(&mut flags, args, "write", "--write")?;
            add_opt(&mut flags, "--from", Some("-".into()));
            pos.push(need(args, "file")?);
        }
        "wc" => pos.extend(texts(args, "paths", true)?),
        "info" => pos.extend(texts(args, "files", true)?),
        "size" => pos.extend(text(args, "dir")?),
        "ps" => {
            add_opt(&mut flags, "--sort", text(args, "sort")?);
            pos.extend(text(args, "name")?);
        }
        "sys" => {}
        "cp" => {
            flag_if(&mut flags, args, "recursive", "--recursive")?;
            flag_if(&mut flags, args, "force", "--force")?;
            pos.push(need(args, "from")?);
            pos.push(need(args, "to")?);
        }
        "mv" => {
            flag_if(&mut flags, args, "force", "--force")?;
            pos.push(need(args, "from")?);
            pos.push(need(args, "to")?);
        }
        "mkdir" => pos.extend(texts(args, "paths", true)?),
        "rm" => {
            flag_if(&mut flags, args, "recursive", "--recursive")?;
            flag_if(&mut flags, args, "write", "--write")?;
            pos.extend(texts(args, "paths", true)?);
        }
        "kill" => {
            flag_if(&mut flags, args, "write", "--write")?;
            flag_if(&mut flags, args, "force", "--force")?;
            pos.extend(pids(args, "pids")?);
        }
        "up" => {
            flag_if(&mut flags, args, "write", "--write")?;
            pos.extend(texts(args, "names", false)?);
        }
        "sub" => {
            flag_if(&mut flags, args, "regex", "--regex")?;
            flag_if(&mut flags, args, "write", "--write")?;
            add_opt(&mut flags, "--expect", uint(args, "expect")?);
            add_opt(&mut flags, "--glob", text(args, "glob")?);
            pos.push(need(args, "old")?);
            pos.push(need(args, "new")?);
            pos.push(need(args, "path")?);
        }
        "run" => {
            add_opt(&mut flags, "--tail", uint(args, "tail")?);
            add_opt(&mut flags, "--timeout", uint(args, "timeout")?);
            for pair in texts(args, "env", false)? {
                flags.push("--env".into());
                flags.push(pair);
            }
            let command = texts(args, "command", true)?;
            if command.is_empty() {
                return Err("command must not be empty".into());
            }
            flags.push("--".into());
            flags.extend(command);
        }
        _ => return Err(format!("unknown tool: {name}")),
    }
    cmd.extend(flags);
    if !pos.is_empty() {
        cmd.push("--".into());
        cmd.extend(pos);
    }
    Ok(cmd)
}

fn call(params: &Value, root: &Path) -> Result<Value, String> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| "missing tool name".to_string())?;
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    if !args.is_object() {
        return Err("arguments must be an object".into());
    }
    let argv = build(name, &args)?;
    let input = if name == "edit" { Some(need(&args, "blocks")?) } else { None };

    let exe = std::env::current_exe().map_err(|e| format!("cannot find jt: {e}"))?;
    let mut command = Command::new(exe);
    command
        .args(&argv)
        .current_dir(root)
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().map_err(|e| format!("cannot start jt: {e}"))?;
    if let Some(input) = input {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(input.as_bytes());
        }
    }
    let out = child.wait_with_output().map_err(|e| format!("jt failed: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let mut text = stdout.into_owned();
    if !stderr.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&stderr);
    }
    // CLI failures print "error[CODE]: ..." on stderr. Exit 1 (no match, or the
    // program run by the run tool) is a normal result, not an MCP error.
    let is_error = stderr.trim_start().starts_with("error[");
    if text.trim().is_empty() {
        let code = out.status.code().unwrap_or(1);
        text = if out.status.success() {
            "(no output)".into()
        } else {
            format!("(exit {code}, no output)")
        };
    }
    let text = text.trim_end_matches(['\r', '\n']).to_string();
    Ok(json!({
        "content": [{ "type": "text", "text": text }],
        "isError": is_error
    }))
}

fn ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn initialize(params: &Value) -> Value {
    let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or_default();
    let version = if VERSIONS.contains(&asked) { asked } else { VERSIONS[0] };
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": {} },
        "serverInfo": { "name": "jitu", "version": env!("CARGO_PKG_VERSION") },
        "instructions": "jt is a compact file and build tool. Use these tools instead of raw shell ls, cat, grep, find, sed, and noisy build commands. Tools that change files preview first unless write is true."
    })
}

/// Handle one JSON-RPC message. `None` means a notification: no reply.
fn handle(msg: &Value, root: &Path) -> Option<Value> {
    let id = msg.get("id").cloned();
    let Some(method) = msg.get("method").and_then(Value::as_str) else {
        return id.map(|id| error(id, -32600, "Invalid Request"));
    };
    let id = id?;
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => ok(id, initialize(&params)),
        "ping" => ok(id, json!({})),
        "tools/list" => ok(id, json!({ "tools": tools() })),
        "tools/call" => match call(&params, root) {
            Ok(result) => ok(id, result),
            Err(message) => error(id, -32602, &message),
        },
        _ => error(id, -32601, &format!("Method not found: {method}")),
    })
}

pub fn run(_args: Args, g: &Global) -> Result<Found, JtError> {
    // Tools get their working directory from here; a relative --root would be
    // applied twice when a tool passes its own relative root.
    let base = if g.root.is_absolute() {
        g.root.clone()
    } else {
        std::env::current_dir().map(|cwd| cwd.join(&g.root)).unwrap_or_else(|_| g.root.clone())
    };
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle(&msg, &base),
            Err(e) => Some(error(Value::Null, -32700, &format!("Parse error: {e}"))),
        };
        if let Some(response) = response {
            if writeln!(stdout, "{response}").and_then(|_| stdout.flush()).is_err() {
                break;
            }
        }
    }
    Ok(Found { lines: Vec::new(), exit: 0 })
}
