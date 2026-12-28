use std::collections::HashSet;

use crate::base::error::JtError;
use crate::base::filter::Filter;
use crate::base::output::{clip_at, Found, Global};
use crate::base::text::{matcher, read_text, refuse_msys_path, BOM};
use crate::base::walk::{walk, Options};

#[derive(clap::Args)]
pub struct Args {
    /// Text to search for (use `--` if it starts with `-`)
    pattern: String,
    /// Files or directories
    #[arg(default_value = ".")]
    paths: Vec<String>,
    /// Treat the pattern as a regex
    #[arg(long)]
    regex: bool,
    #[arg(short, long)]
    ignore_case: bool,
    /// Context lines above and below
    #[arg(short = 'C', long, default_value_t = 0)]
    context: usize,
    /// File names only
    #[arg(long)]
    files: bool,
    /// Only files matching this glob
    #[arg(long)]
    glob: Option<String>,
    /// Skip files and folders matching this glob; repeatable
    #[arg(long)]
    exclude: Vec<String>,
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    refuse_msys_path(&args.pattern)?;
    if args.pattern.contains('\n') {
        let msg = "grep matches one line at a time";
        return Err(JtError::usage(msg, "search for one of the lines, with -C for context"));
    }
    let re = matcher(&args.pattern, args.regex, args.ignore_case)?;
    let filter = args.glob.as_deref().map(Filter::new).transpose()?;
    let exclude = args.exclude.iter().map(|g| Filter::new(g)).collect::<Result<Vec<_>, _>>()?;
    // A folder name excludes everything under it.
    let excluded = |rel: &str| {
        let parts = rel.match_indices('/').map(|(i, _)| &rel[..i]).chain([rel]);
        parts.into_iter().any(|p| exclude.iter().any(|f| f.matches(p, ".")))
    };
    let (mut out, mut unreadable) = (Vec::new(), 0);
    let shown = g.offset.saturating_add(g.limit.get());
    let mut entries = Vec::new();
    for path in &args.paths {
        entries.extend(walk(g, path, Options { hidden: true, ..Options::default() })?);
    }
    // Overlapping paths must not report a file twice.
    let mut seen = HashSet::new();
    entries.retain(|e| seen.insert(e.rel.clone()));
    for entry in entries {
        let skipped = entry.is_dir || (entry.is_link && entry.depth > 0);
        if skipped
            || excluded(&entry.rel)
            || filter.as_ref().is_some_and(|f| !args.paths.iter().any(|p| f.matches(&entry.rel, p)))
        {
            continue;
        }
        let text = match read_text(&entry.path) {
            Ok(Ok(text)) => text,
            // A file named directly that cannot be searched is an error.
            Ok(Err(_)) if entry.depth == 0 => {
                let msg = format!("{} is binary or not UTF-8", entry.rel);
                return Err(JtError::refused("BINARY", msg, "jt info  (see what it is)"));
            }
            Err(e) if entry.depth == 0 => return Err(e),
            Err(e) => {
                eprintln!("warning: skipped: {}", e.msg);
                continue;
            }
            Ok(Err(text_file)) => {
                unreadable += usize::from(text_file);
                continue;
            }
        };
        let lines: Vec<&str> = text.trim_start_matches(BOM).lines().collect();
        let hits: Vec<usize> = (0..lines.len()).filter(|&i| re.is_match(lines[i])).collect();
        if args.files {
            if !hits.is_empty() {
                out.push(entry.rel);
            }
            continue;
        }
        let mut next = 0;
        for &hit in &hits {
            let from = hit.saturating_sub(args.context).max(next);
            let to = hit.saturating_add(args.context).saturating_add(1).min(lines.len());
            for (i, line) in lines.iter().enumerate().take(to).skip(from) {
                let (a, b) = if hits.binary_search(&i).is_ok() { (':', ':') } else { ('-', '-') };
                if out.len() >= shown {
                    out.push(String::new());
                    continue;
                }
                out.push(format!(
                    "{}{a}{}{b} {}",
                    entry.rel,
                    i + 1,
                    clip_at(line, re.find(line).map_or(0, |m| m.start()))
                ));
            }
            next = next.max(to);
        }
    }
    let found = !out.is_empty();
    if unreadable > 0 {
        out.push(format!("{unreadable} files skipped (not UTF-8)"));
    }
    Ok(Found::new(out, found))
}
