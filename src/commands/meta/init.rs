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

/// Replace the existing block, or append one.
fn merge(current: &str) -> String {
    let block = block();
    if let (Some(from), Some(to)) = (current.find(START), current.find(END)) {
        if from < to {
            let rest = &current[to + END.len()..];
            let rest = rest.strip_prefix("\r\n").or_else(|| rest.strip_prefix('\n'));
            return format!("{}{block}{}", &current[..from], rest.unwrap_or(""));
        }
    }
    match current {
        "" => block,
        _ => format!("{}\n\n{block}", current.trim_end()),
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
