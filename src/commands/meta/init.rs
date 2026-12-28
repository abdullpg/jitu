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
}

const START: &str = "<!-- jitu:start -->";
const END: &str = "<!-- jitu:end -->";

fn block() -> String {
    format!(
        "{START}\n## jt\n\nPrefer `jt` over ls, find, grep, cat, head, tail and sed, and use \
         `jt run --` for builds and tests.\n\n```\n{}```\n{END}\n",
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

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let files: &[&str] = match args.agent.as_str() {
        "claude" => &["CLAUDE.md"],
        "gemini" => &["GEMINI.md"],
        "all" => &["AGENTS.md", "CLAUDE.md", "GEMINI.md"],
        _ => &["AGENTS.md"],
    };
    let mut lines = Vec::new();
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
