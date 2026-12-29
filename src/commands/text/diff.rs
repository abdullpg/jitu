//! Unified diff between two files.
use std::time::Duration;

use similar::TextDiff;

use crate::base::error::JtError;
use crate::base::output::{clip, Found, Global};
use crate::base::text::{read_text, BOM};

#[derive(clap::Args)]
pub struct Args {
    /// Old file
    old: String,
    /// New file
    new: String,
    /// Context lines around changes
    #[arg(short = 'C', long, default_value_t = 3)]
    context: usize,
}

fn read(name: &str, g: &Global) -> Result<String, JtError> {
    let path = g.root.join(name);
    if !path.is_file() {
        let msg = format!("not a file: {name}");
        return Err(JtError::io("NOT_FOUND", msg, "jt find <name>  (look up the right path)"));
    }
    let Ok(text) = read_text(&path)? else {
        let msg = format!("{name} is binary or not UTF-8");
        return Err(JtError::refused("BINARY", msg, "jt info  (see what it is)"));
    };
    let text = text.strip_prefix(BOM).unwrap_or(&text).to_string();
    Ok(text)
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let old = read(&args.old, g)?;
    let new = read(&args.new, g)?;
    if old == new {
        return Ok(Found { lines: Vec::new(), exit: 1 });
    }
    let diff = TextDiff::configure()
        // A very large diff falls back to a coarser one.
        .timeout(Duration::from_secs(2))
        .diff_lines(&old, &new)
        .unified_diff()
        .context_radius(args.context)
        .header(&args.old, &args.new)
        .to_string();
    let lines = diff.lines().map(clip).collect();
    Ok(Found { lines, exit: 0 })
}
