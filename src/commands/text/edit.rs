//! Several exact replacements in one file, all or nothing.
use std::io::Read;
use std::time::Duration;

use similar::TextDiff;

use crate::base::error::JtError;
use crate::base::output::{clip, Found, Global};
use crate::base::text::{read_utf8, write_atomic, BOM};

#[derive(clap::Args)]
pub struct Args {
    file: String,
    /// Blocks: "@@old", lines, "@@new", lines, "@@end" (default: stdin)
    #[arg(long, default_value = "-")]
    from: String,
    /// Apply the change (without this it is only a preview)
    #[arg(long)]
    write: bool,
}

/// `(old, new)` pairs; every line in a block ends with "\n".
fn parse(input: &str) -> Result<Vec<(String, String)>, JtError> {
    let bad = |msg: String| JtError::usage(msg, "@@old, lines, @@new, lines, @@end");
    let mut blocks = Vec::new();
    let mut lines = input.lines().enumerate();
    while let Some((n, line)) = lines.next() {
        if line.trim().is_empty() {
            continue;
        }
        if line != "@@old" {
            return Err(bad(format!("line {}: expected @@old", n + 1)));
        }
        let (mut old, mut new) = (String::new(), String::new());
        let mut part = &mut old;
        let (mut split, mut closed) = (false, false);
        for (_, line) in lines.by_ref() {
            match line {
                "@@new" if !split => {
                    split = true;
                    part = &mut new;
                }
                "@@end" if split => {
                    closed = true;
                    break;
                }
                _ => {
                    part.push_str(line);
                    part.push('\n');
                }
            }
        }
        if !closed || old.is_empty() {
            return Err(bad(format!(
                "block {} is not closed or has no old lines",
                blocks.len() + 1
            )));
        }
        blocks.push((old, new));
    }
    if blocks.is_empty() {
        return Err(bad("no blocks".to_string()));
    }
    Ok(blocks)
}

/// Positions where `old` starts at the beginning of a line.
fn matches(text: &str, old: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if text[at..].starts_with(old) {
            found.push(at);
        }
        at += line.len();
    }
    found
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let fail = |e: std::io::Error| JtError::io("READ", e.to_string(), "check the blocks file");
    let input = if args.from == "-" {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).map_err(fail)?;
        text
    } else {
        std::fs::read_to_string(g.root.join(&args.from)).map_err(fail)?
    };
    let blocks = parse(input.trim_start_matches(BOM))?;

    let path = g.root.join(&args.file);
    let before = read_utf8(&path)?.ok_or_else(|| {
        let msg = format!("{} is binary or not UTF-8", args.file);
        JtError::refused("BINARY", msg, "jt edit changes UTF-8 text only")
    })?;
    let body = before.strip_prefix(BOM).unwrap_or(&before);
    let crlf = body.matches("\r\n").count();
    if crlf > 0 && crlf != body.matches('\n').count() {
        let msg = format!("{} mixes LF and CRLF", args.file);
        return Err(JtError::refused("MIXED", msg, "use jt sub, which keeps each ending"));
    }
    let mut text = body.replace("\r\n", "\n");
    // Blocks are whole lines, so the last line needs its newline meanwhile.
    let open_end = !text.is_empty() && !text.ends_with('\n');
    if open_end {
        text.push('\n');
    }
    for (i, (old, new)) in blocks.iter().enumerate() {
        let found = matches(&text, old);
        let &[at] = found.as_slice() else {
            let msg = format!(
                "block {} matches {} times, expected 1; nothing was written",
                i + 1,
                found.len()
            );
            return Err(JtError::refused("EXPECT", msg, "jt read the file, then fix the block"));
        };
        text.replace_range(at..at + old.len(), new);
    }
    if open_end && text.ends_with('\n') {
        text.pop();
    }
    if crlf > 0 {
        text = text.replace('\n', "\r\n");
    }
    let bom = if before.starts_with(BOM) { "\u{feff}" } else { "" };
    let after = format!("{bom}{text}");

    if args.write {
        let failed = |e: std::io::Error| {
            let msg = format!("{}: {e}; nothing was written", args.file);
            JtError::io("WRITE", msg, "make the file writable, then run again")
        };
        // canonicalize: a symlink stays a symlink, its target is written.
        let target = path.canonicalize().map_err(failed)?;
        std::fs::OpenOptions::new().write(true).open(&target).map_err(failed)?;
        write_atomic(&target, &after).map_err(failed)?;
        return Ok(vec![format!("{} blocks applied to {}", blocks.len(), args.file)].into());
    }
    let diff = TextDiff::configure()
        .timeout(Duration::from_secs(2))
        .diff_lines(&before, &after)
        .unified_diff()
        .context_radius(2)
        .header(&args.file, &args.file)
        .to_string();
    let mut lines = vec![format!("{} blocks match. Add --write to apply.", blocks.len())];
    lines.extend(diff.lines().map(clip));
    Ok(lines.into())
}
