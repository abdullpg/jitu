use std::io::Write;
use std::num::NonZeroUsize;
use std::path::PathBuf;

/// Options shared by every command.
#[derive(clap::Args)]
pub struct Global {
    /// JSON output
    #[arg(long, global = true)]
    pub json: bool,
    /// Maximum number of output lines
    #[arg(long, global = true, default_value = "100")]
    pub limit: NonZeroUsize,
    /// Skip this many output lines
    #[arg(long, global = true, default_value_t = 0)]
    pub offset: usize,
    /// Base directory for paths
    #[arg(long, global = true, default_value = ".")]
    pub root: PathBuf,
}

/// Result of a command.
pub struct Found {
    pub lines: Vec<String>,
    pub exit: u8,
}

impl Found {
    /// Exit 0 when something was found, 1 otherwise.
    pub fn new(lines: Vec<String>, found: bool) -> Self {
        Self { lines, exit: u8::from(!found) }
    }
}

impl From<Vec<String>> for Found {
    fn from(lines: Vec<String>) -> Self {
        let found = !lines.is_empty();
        Self::new(lines, found)
    }
}

pub const MAX_LINE: usize = 300;

/// Shorten a long line for display, keeping byte position `at` visible.
pub fn clip_at(line: &str, at: usize) -> String {
    if line.chars().count() <= MAX_LINE {
        return line.to_string();
    }
    let skip = line[..at.min(line.len())].chars().count().saturating_sub(MAX_LINE / 3);
    let mut out: String = line.chars().skip(skip).take(MAX_LINE).collect();
    if skip > 0 {
        out.insert(0, '…');
    }
    if line.chars().count() > skip + MAX_LINE {
        out.push('…');
    }
    out
}

pub fn clip(line: &str) -> String {
    clip_at(line, 0)
}

/// Text from files and programs must not drive the terminal.
pub fn printable(line: &str) -> String {
    line.chars().map(|c| if c.is_control() && c != '\t' { '\u{fffd}' } else { c }).collect()
}

pub fn emit(lines: &[String], g: &Global) {
    let total = lines.len();
    let start = g.offset.min(total);
    let end = start.saturating_add(g.limit.get()).min(total);
    let page: Vec<String> = lines[start..end].iter().map(|l| printable(l)).collect();
    let next = (end < total).then_some(end);
    // A closed pipe (e.g. `| head`) is not an error.
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    if g.json {
        let body = serde_json::json!({ "lines": page, "total": total, "next_offset": next });
        let _ = writeln!(out, "{body}");
        return;
    }
    for line in &page {
        let _ = writeln!(out, "{line}");
    }
    if let Some(next) = next {
        let _ = writeln!(out, "... {} more: --offset {next}", total - end);
    }
    let _ = out.flush();
}
