use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

use regex::{Captures, NoExpand, Regex};
use similar::TextDiff;

use crate::base::error::JtError;
use crate::base::filter::Filter;
use crate::base::output::{clip, Found, Global};
use crate::base::text::{any_newline, matcher, read_utf8, refuse_msys_path, write_atomic, BOM};
use crate::base::walk::{walk, Options};

#[derive(clap::Args)]
pub struct Args {
    /// [old] [new] <path>
    // Three separate arguments: one list would swallow the options after it.
    #[arg(value_name = "OLD", allow_hyphen_values = true)]
    first: String,
    #[arg(value_name = "NEW", allow_hyphen_values = true)]
    second: Option<String>,
    #[arg(value_name = "PATH", allow_hyphen_values = true)]
    third: Option<String>,
    /// Read the old text from a file (`-` = stdin)
    #[arg(long)]
    old_file: Option<String>,
    /// Read the new text from a file (`-` = stdin)
    #[arg(long)]
    new_file: Option<String>,
    /// Apply the change (without this it is only a preview)
    #[arg(long)]
    write: bool,
    /// Refuse unless there are exactly N matches
    #[arg(long)]
    expect: Option<usize>,
    /// Treat <old> as a regex
    #[arg(long)]
    regex: bool,
    /// Only files matching this glob
    #[arg(long)]
    glob: Option<String>,
}

struct Change {
    rel: String,
    path: PathBuf,
    before: String,
    after: String,
}

const EXAMPLE: &str = "jt sub 'old' 'new' src/file.rs";

/// Text from a positional argument or from `--old-file` / `--new-file`.
fn source(
    g: &Global,
    file: Option<&str>,
    positional: &mut impl Iterator<Item = String>,
) -> Result<String, JtError> {
    let fail = |e: std::io::Error| JtError::io("READ", e.to_string(), "check the text file path");
    let text = match file {
        None => return Ok(positional.next().unwrap_or_default()),
        Some("-") => {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text).map_err(fail)?;
            text
        }
        Some(name) => std::fs::read_to_string(g.root.join(name)).map_err(fail)?,
    };
    Ok(text.strip_prefix(BOM).map(str::to_string).unwrap_or(text))
}

fn strip_final_newline(text: &mut String) {
    if text.ends_with('\n') {
        text.pop();
        if text.ends_with('\r') {
            text.pop();
        }
    }
}

fn to_crlf(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

/// Reject `$name` references to groups the pattern does not have.
fn check_groups(re: &Regex, replacement: &str) -> Result<(), JtError> {
    let reference = Regex::new(r"\$(\$|\{[^}]*\}|[0-9A-Za-z_]+)").expect("valid pattern");
    for found in reference.captures_iter(replacement) {
        let name = found[1].trim_start_matches('{').trim_end_matches('}');
        let known = name == "$"
            || name.parse::<usize>().is_ok_and(|n| n < re.captures_len())
            || re.capture_names().flatten().any(|n| n == name);
        if !known {
            let msg = format!("unknown capture group ${name} in the replacement");
            return Err(JtError::usage(msg, "write $$ for a literal $, or ${1} before text"));
        }
    }
    Ok(())
}

/// Count matches and build the new content, keeping each line ending style.
fn replace(body: &str, re: &Regex, new: &str, regex: bool) -> (usize, String) {
    let lf = body.matches('\n').count();
    let crlf = body.matches("\r\n").count();
    // A file that is CRLF throughout is edited as LF and converted back.
    let uniform = crlf > 0 && crlf == lf;
    let mixed = crlf > 0 && crlf < lf;
    let text = if uniform { body.replace("\r\n", "\n") } else { body.to_string() };
    let new = new.replace("\r\n", "\n");

    // "^" also matches after the final newline, where there is no line.
    let phantom =
        |start: usize, end: usize| start == end && start == text.len() && text.ends_with('\n');
    let hits = re.find_iter(&text).filter(|m| !phantom(m.start(), m.end())).count();
    let replaced = if regex {
        re.replace_all(&text, |found: &Captures| {
            let mut out = String::new();
            let whole = found.get(0).expect("group 0");
            if !phantom(whole.start(), whole.end()) {
                found.expand(&new, &mut out);
            }
            out
        })
        .into_owned()
    } else if mixed {
        re.replace_all(&text, |found: &Captures| {
            // Follow the ending of the line the match starts on.
            let start = found.get(0).map_or(0, |m| m.start());
            match text[start..].find('\n') {
                Some(i) if text[..start + i].ends_with('\r') => to_crlf(&new),
                _ => new.clone(),
            }
        })
        .into_owned()
    } else {
        re.replace_all(&text, NoExpand(&new)).into_owned()
    };
    (hits, if uniform { to_crlf(&replaced) } else { replaced })
}

fn pattern(old: &str, new: &str, regex: bool) -> Result<Regex, JtError> {
    let old = old.replace("\r\n", "\n");
    if !regex {
        return any_newline(&old);
    }
    let re = matcher(&old, true, false)?;
    check_groups(&re, &new.replace("\r\n", "\n"))?;
    Ok(re)
}

/// Every target is opened for writing first, so a locked or read-only file
/// stops the run before anything changes.
fn write_all(changes: &[Change]) -> Result<(), JtError> {
    let mut targets = Vec::new();
    for change in changes {
        let fail = |e: std::io::Error| {
            let msg = format!("{}: {e}; nothing was written", change.rel);
            JtError::io("WRITE", msg, "make the file writable, then run again")
        };
        // canonicalize: a symlink stays a symlink, its target is written.
        let target = change.path.canonicalize().map_err(fail)?;
        std::fs::OpenOptions::new().write(true).open(&target).map_err(fail)?;
        targets.push(target);
    }
    let mut done: Vec<&str> = Vec::new();
    for (change, target) in changes.iter().zip(targets) {
        write_atomic(&target, &change.after).map_err(|e| {
            let msg = format!("{}: {e}; already written: [{}]", change.rel, done.join(", "));
            JtError::io("PARTIAL", msg, "fix the file, then run again")
        })?;
        done.push(&change.rel);
    }
    Ok(())
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let given: Vec<String> =
        [Some(args.first), args.second, args.third].into_iter().flatten().collect();
    let from_files = [&args.old_file, &args.new_file].iter().filter(|f| f.is_some()).count();
    if given.len() != 3 - from_files {
        return Err(JtError::usage("wrong number of arguments", EXAMPLE));
    }
    if args.old_file.as_deref() == Some("-") && args.new_file.as_deref() == Some("-") {
        return Err(JtError::usage("stdin can only be used once", "put one of them in a file"));
    }
    for text in &given[..given.len() - 1] {
        refuse_msys_path(text)?;
    }
    let mut positional = given.into_iter();
    let mut old = source(g, args.old_file.as_deref(), &mut positional)?;
    let mut new = source(g, args.new_file.as_deref(), &mut positional)?;
    let path = positional.next().unwrap_or_default();
    // Files and pipes end with a newline that an argument does not have.
    match (args.old_file.is_some(), args.new_file.is_some()) {
        (true, false) if !new.ends_with('\n') => strip_final_newline(&mut old),
        (false, true) if !old.ends_with('\n') => strip_final_newline(&mut new),
        _ => {}
    }
    if old.is_empty() {
        return Err(JtError::usage("the old text is empty", EXAMPLE));
    }
    let filter = args.glob.as_deref().map(Filter::new).transpose()?;

    let re = pattern(&old, &new, args.regex)?;
    let opt = Options { hidden: true, ..Options::default() };
    let (mut changes, mut total, mut files, mut skipped) = (Vec::new(), 0, 0, 0);
    for entry in walk(g, &path, opt)? {
        let ignored = entry.is_dir || (entry.is_link && entry.depth > 0);
        if ignored || filter.as_ref().is_some_and(|f| !f.matches(&entry.rel, &path)) {
            continue;
        }
        let text = match read_utf8(&entry.path) {
            Ok(Some(text)) => text,
            Ok(None) if entry.depth == 0 => {
                let msg = format!("{} is binary or not UTF-8", entry.rel);
                return Err(JtError::refused("BINARY", msg, "jt sub edits UTF-8 text only"));
            }
            Ok(None) => {
                skipped += 1;
                continue;
            }
            Err(e) => return Err(e),
        };
        let (bom, body) = match text.strip_prefix(BOM) {
            Some(rest) => ("\u{feff}", rest),
            None => ("", text.as_str()),
        };
        let (hits, replaced) = replace(body, &re, &new, args.regex);
        if hits == 0 {
            continue;
        }
        total += hits;
        files += 1;
        let after = format!("{bom}{replaced}");
        if after != text {
            changes.push(Change { rel: entry.rel, path: entry.path, before: text, after });
        }
    }

    if let Some(expected) = args.expect.filter(|&n| n != total) {
        let msg = format!("{total} matches, expected {expected}; nothing was written");
        return Err(JtError::refused("EXPECT", msg, "preview without --write and --expect"));
    }

    let mut lines = Vec::new();
    if args.write {
        write_all(&changes)?;
        if total > 0 {
            lines.push(format!("{total} replaced in {files} files."));
        }
    } else if total > 0 {
        // Summary first so truncating the diff never hides it.
        lines.push(format!("{total} matches in {files} files. Add --write to apply."));
        for change in &changes {
            let diff = TextDiff::configure()
                // A very large diff falls back to a coarser one.
                .timeout(Duration::from_secs(2))
                .diff_lines(&change.before, &change.after)
                .unified_diff()
                .context_radius(2)
                .header(&change.rel, &change.rel)
                .to_string();
            lines.extend(diff.lines().map(clip));
        }
    }
    if skipped > 0 {
        lines.push(format!("{skipped} files skipped (not UTF-8)"));
    }
    Ok(Found::new(lines, total > 0))
}
