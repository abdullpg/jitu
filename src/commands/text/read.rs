use std::collections::VecDeque;
use std::io::{BufRead, Read};

use crate::base::error::JtError;
use crate::base::output::{clip, Found, Global};
use crate::base::text::{read_text, BOM};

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

fn binary(path: &str) -> JtError {
    let msg = format!("{path} is binary or not UTF-8");
    JtError::refused("BINARY", msg, "use a tool made for this format")
}

/// UTF-16 needs the whole file decoded; everything else is read in pieces.
fn wide(bytes: &[u8]) -> bool {
    matches!(bytes.get(..2), Some([0xff, 0xfe]) | Some([0xfe, 0xff]))
}

fn formatted(line_no: usize, line: &str) -> String {
    format!("{line_no}: {}", clip(line))
}

/// Stream UTF-8 lines; stops at `to` when no tail is asked, so a range near the
/// start never reads the rest of a huge file.
fn one(
    path: &str,
    full: &std::path::Path,
    range: Option<(usize, usize)>,
    tail: Option<usize>,
) -> Result<(Vec<String>, bool), JtError> {
    let (from, to) = range.unwrap_or((1, usize::MAX));
    if from == 0 || from > to {
        return Err(JtError::usage("invalid line range", "jt read file:10-20"));
    }
    if !full.is_file() {
        let msg = format!("not a file: {path}");
        return Err(JtError::io("NOT_FOUND", msg, "jt find <name>  (look up the right path)"));
    }
    let fail = |e: std::io::Error| {
        JtError::io("READ", format!("{}: {e}", full.display()), "check the path and permissions")
    };
    let mut file = std::fs::File::open(full).map_err(fail)?;
    let mut first = Vec::new();
    file.by_ref().take(8192).read_to_end(&mut first).map_err(fail)?;

    if wide(&first) {
        let Ok(text) = read_text(full)? else { return Err(binary(path)) };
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
            .map(|(i, line)| formatted(i + 1, line))
            .collect();
        let found = range.is_none() || !lines.is_empty();
        return Ok((lines, found));
    }
    if first.contains(&0) {
        return Err(binary(path));
    }

    let mut reader = std::io::BufReader::new(std::io::Cursor::new(first).chain(file));
    let mut raw = Vec::new();
    let (mut line_no, mut lines) = (0usize, Vec::new());
    // With --tail only the last N lines of the whole file are kept, then the
    // range is applied to them, as when the full text was read.
    let mut kept: VecDeque<(usize, String)> = VecDeque::new();
    let mut first_line = true;
    loop {
        raw.clear();
        if reader.read_until(b'\n', &mut raw).map_err(fail)? == 0 {
            break;
        }
        if raw.contains(&0) {
            return Err(binary(path));
        }
        let Ok(mut line) = std::str::from_utf8(&raw) else { return Err(binary(path)) };
        line_no += 1;
        if let Some(rest) = line.strip_suffix('\n') {
            line = rest;
            if let Some(rest) = line.strip_suffix('\r') {
                line = rest;
            }
        }
        if first_line {
            line = line.trim_start_matches(BOM);
            first_line = false;
        }
        let text = formatted(line_no, line);
        match tail {
            Some(0) => {}
            Some(n) => {
                if kept.len() == n {
                    kept.pop_front();
                }
                kept.push_back((line_no, text));
            }
            None if line_no >= from && line_no <= to => {
                lines.push(text);
                // Without a tail nothing after `to` can show.
                // shortcut: bytes after `to` are not checked for UTF-8 or NUL.
                if range.is_some() && line_no >= to {
                    break;
                }
            }
            None => {}
        }
    }
    if tail.is_some() {
        lines = kept.into_iter().filter(|(n, _)| *n >= from && *n <= to).map(|(_, t)| t).collect();
    }
    // An empty file without a range still succeeds.
    let found = range.is_none() || !lines.is_empty();
    Ok((lines, found))
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let many = args.targets.len() > 1;
    let (mut lines, mut found) = (Vec::new(), true);
    for target in &args.targets {
        let (path, range) = split_range(target);
        let (body, ok) = one(path, &g.root.join(path), range, args.tail)?;
        if many {
            lines.push(format!("== {path}"));
        }
        lines.extend(body);
        found &= ok;
    }
    Ok(Found::new(lines, found))
}
