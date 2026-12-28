use serde_json::{json, Value};

use crate::base::error::JtError;
use crate::base::output::{Found, Global};
use crate::base::text::{read_utf8, write_atomic};

#[derive(clap::Args)]
pub struct Args {
    /// agents = AGENTS.md (Codex, opencode, others), claude, gemini or all
    #[arg(long, default_value = "agents", value_parser = ["agents", "claude", "gemini", "all"])]
    agent: String,
    /// Write the files (without this it is only a preview)
    #[arg(long)]
    write: bool,
    /// Also add the `jt hook` check to Claude Code's settings.json
    #[arg(long)]
    hook: bool,
}

const START: &str = "<!-- jitu:start -->";
const END: &str = "<!-- jitu:end -->";

fn block() -> String {
    format!(
        "{START}\n## jt\n\nYou MUST use `jt` instead of ls, find, grep, cat, head, tail and sed, and \
         MUST run builds and tests with `jt run --`. These rules are not optional:\n\n\
         1. One command per tool call. Never chain with `;` or `&&`.\n\
         2. Never feed a heredoc to python or cat. Create files with your file tool.\n\
         3. Change files with `jt edit` or `jt sub`, never with a throwaway script.\n\n\
         ```\n{}```\n{END}\n",
        include_str!("ai.txt")
    )
}

/// Byte offsets of the first line that is exactly `marker`, after `from`.
fn marker_line(text: &str, marker: &str, from: usize) -> Option<(usize, usize)> {
    let mut at = from;
    for line in text[from..].split_inclusive('\n') {
        let end = at + line.len();
        if line.trim_end() == marker {
            return Some((at, end));
        }
        at = end;
    }
    None
}

/// Replace the existing block, or append one. Markers in prose do not count.
fn merge(current: &str) -> String {
    let crlf = current.contains("\r\n");
    let ending = if crlf { "\r\n" } else { "\n" };
    let block = block().replace('\n', ending);
    if let Some((from, after)) = marker_line(current, START, 0) {
        if let Some((_, to)) = marker_line(current, END, after) {
            return format!("{}{block}{}", &current[..from], &current[to..]);
        }
    }
    match current {
        "" => block,
        _ => format!("{}{ending}{ending}{block}", current.trim_end()),
    }
}

const HOOK: &str = "jt hook";

/// `settings` with the hook added, or `None` when it is already there.
fn with_hook(settings: &str) -> Option<Option<String>> {
    let mut json: Value = match settings.trim() {
        "" => json!({}),
        text => serde_json::from_str(text).ok()?,
    };
    let events = json.as_object_mut()?.entry("hooks").or_insert_with(|| json!({}));
    let list = events.as_object_mut()?.entry("PreToolUse").or_insert_with(|| json!([]));
    let list = list.as_array_mut()?;
    let present = list
        .iter()
        .flat_map(|group| group["hooks"].as_array().into_iter().flatten())
        .any(|hook| hook["command"] == HOOK);
    if present {
        return Some(None);
    }
    list.push(json!({
        "matcher": "Bash|PowerShell",
        "hooks": [{ "type": "command", "command": HOOK }]
    }));
    Some(Some(format!("{}\n", serde_json::to_string_pretty(&json).ok()?)))
}

/// Add the hook to `.claude/settings.json`, keeping everything else.
fn install_hook(g: &Global, write: bool) -> Result<String, JtError> {
    // `--root ~/.claude` is the folder itself, as for the global CLAUDE.md.
    let inside = g.root.canonicalize().is_ok_and(|r| r.ends_with(".claude"));
    let dir = if inside { g.root.clone() } else { g.root.join(".claude") };
    let path = dir.join("settings.json");
    let name = path.display().to_string();
    let fail =
        |e: std::io::Error| JtError::io("WRITE", format!("{name}: {e}"), "check permissions");
    if path.symlink_metadata().is_ok_and(|m| m.is_symlink()) {
        return Err(JtError::refused("LINK", format!("{name} is a link"), "edit its target"));
    }
    let current =
        if path.exists() { read_utf8(&path)?.unwrap_or_else(|| "?".into()) } else { String::new() };
    let next = with_hook(&current).ok_or_else(|| {
        let msg = format!("{name} is not settings JSON; nothing was changed");
        JtError::refused("JSON", msg, "fix the file first")
    })?;
    Ok(match next {
        None => format!("{name}: hook already there"),
        Some(text) if write => {
            std::fs::create_dir_all(&dir).map_err(fail)?;
            write_atomic(&path, &text).map_err(fail)?;
            format!("{name}: hook added; restart Claude Code")
        }
        Some(_) => format!("{name}: would add the jt hook. Add --write to apply."),
    })
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let files: &[&str] = match args.agent.as_str() {
        "claude" => &["CLAUDE.md"],
        "gemini" => &["GEMINI.md"],
        "all" => &["AGENTS.md", "CLAUDE.md", "GEMINI.md"],
        _ => &["AGENTS.md"],
    };
    if args.hook && !matches!(args.agent.as_str(), "claude" | "all") {
        return Err(JtError::usage("--hook is for Claude Code", "jt init --agent claude --hook"));
    }
    let mut lines = Vec::new();
    // First, so a broken settings file stops the run before anything is written.
    if args.hook {
        lines.push(install_hook(g, args.write)?);
    }
    for name in files {
        let path = g.root.join(name);
        // A link could copy a file from elsewhere into the project, or create one there.
        if path.symlink_metadata().is_ok_and(|m| m.is_symlink()) {
            let msg = format!("{name} is a link");
            return Err(JtError::refused("LINK", msg, "edit its target yourself"));
        }
        let current = if path.exists() {
            read_utf8(&path)?.ok_or_else(|| {
                let msg = format!("{name} is not UTF-8");
                JtError::refused("BINARY", msg, "convert it to UTF-8 first")
            })?
        } else {
            String::new()
        };
        let next = merge(&current);
        if next == current {
            lines.push(format!("{name}: up to date"));
        } else if args.write {
            write_atomic(&path, &next)
                .map_err(|e| JtError::io("WRITE", format!("{name}: {e}"), "check permissions"))?;
            lines.push(format!("{name}: written"));
        } else {
            lines.push(format!("{name}: would add the jt block. Add --write to apply."));
        }
    }
    Ok(lines.into())
}
