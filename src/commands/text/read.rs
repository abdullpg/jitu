use crate::base::error::JtError;
use crate::base::output::{clip, Found, Global};
use crate::base::text::{read_utf8, BOM};

#[derive(clap::Args)]
pub struct Args {
    /// file, file:12 or file:12-40; several allowed
    #[arg(required = true)]
    targets: Vec<String>,
    /// Only the last N lines of each file
    #[arg(long)]
    tail: Option<usize>,
}

/// Split off a `:from` / `:from-to` suffix; `C:\...` is not a range.
fn split_range(target: &str) -> (&str, Option<(usize, usize)>) {
    let parse = |s: &str| {
        let (a, b) = s.split_once('-').unwrap_or((s, s));
        Some((a.parse().ok()?, b.parse().ok()?))
    };
    match target.rsplit_once(':') {
        Some((path, suffix)) => match parse(suffix) {
            Some(range) => (path, Some(range)),
            None => (target, None),
        },
        None => (target, None),
    }
}

fn one(target: &str, tail: Option<usize>, g: &Global) -> Result<(Vec<String>, bool), JtError> {
    let (path, range) = split_range(target);
    let (from, to) = range.unwrap_or((1, usize::MAX));
    if from == 0 || from > to {
        return Err(JtError::usage("invalid line range", "jt read file:10-20"));
    }
    let full = g.root.join(path);
    if !full.is_file() {
        let msg = format!("not a file: {path}");
        return Err(JtError::io("NOT_FOUND", msg, "jt find <name>  (look up the right path)"));
    }
    let Some(text) = read_utf8(&full)? else {
        let msg = format!("{path} is binary or not UTF-8");
        return Err(JtError::refused("BINARY", msg, "use a tool made for this format"));
    };
    let text = text.trim_start_matches(BOM);
    let skip = match tail {
        Some(n) => text.lines().count().saturating_sub(n).max(from - 1),
        None => from - 1,
    };
    let lines: Vec<String> = text
        .lines()
        .enumerate()
        .take(to)
        .skip(skip)
        .map(|(i, line)| format!("{}: {}", i + 1, clip(line)))
        .collect();
    // An empty file without a range still succeeds.
    let found = range.is_none() || !lines.is_empty();
    Ok((lines, found))
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let many = args.targets.len() > 1;
    let (mut lines, mut found) = (Vec::new(), true);
    for target in &args.targets {
        let (body, ok) = one(target, args.tail, g)?;
        if many {
            lines.push(format!("== {}", split_range(target).0));
        }
        lines.extend(body);
        found &= ok;
    }
    Ok(Found::new(lines, found))
}
