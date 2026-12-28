use std::collections::HashSet;

use crate::base::error::JtError;
use crate::base::filter::Filter;
use crate::base::output::{clip_at, Found, Global};
use crate::base::text::{matcher, read_utf8, BOM};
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
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let re = matcher(&args.pattern, args.regex, args.ignore_case)?;
    let filter = args.glob.as_deref().map(Filter::new).transpose()?;
    let mut out = Vec::new();
    let mut entries = Vec::new();
    for path in &args.paths {
        entries.extend(walk(g, path, Options { hidden: true, ..Options::default() })?);
    }
    // Overlapping paths must not report a file twice.
    let mut seen = HashSet::new();
    entries.retain(|e| seen.insert(e.rel.clone()));
    for entry in entries {
        let skipped = entry.is_dir || (entry.is_link && entry.depth > 0);
        if skipped || filter.as_ref().is_some_and(|f| !f.matches(&entry.rel)) {
            continue;
        }
        let text = match read_utf8(&entry.path) {
            Ok(Some(text)) => text,
            // A file named directly that cannot be read is an error.
            Err(e) if entry.depth == 0 => return Err(e),
            Err(e) => {
                eprintln!("warning: skipped: {}", e.msg);
                continue;
            }
            Ok(None) => continue,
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
    Ok(out.into())
}
