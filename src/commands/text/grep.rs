use std::collections::HashSet;

use regex::Regex;

use crate::base::error::JtError;
use crate::base::filter::Filter;
use crate::base::output::{clip_at, Found, Global};
use crate::base::parallel;
use crate::base::text::{matcher, read_text, refuse_msys_path, BOM};
use crate::base::walk::{walk, Entry, Options};

#[derive(clap::Args)]
pub struct Args {
    #[arg(allow_hyphen_values = true)]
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

struct Work {
    lines: Vec<String>,
    /// Output lines past the limit; kept as empty lines so the count stays right.
    extra: usize,
    unreadable: usize,
    warnings: Vec<String>,
}

impl Work {
    fn push(&mut self, line: String, shown: usize) {
        if self.lines.len() < shown {
            self.lines.push(line);
        } else {
            self.extra += 1;
        }
    }
}

fn search(entry: &Entry, args: &Args, re: &Regex, shown: usize) -> Result<Work, JtError> {
    let mut work = Work { lines: Vec::new(), extra: 0, unreadable: 0, warnings: Vec::new() };
    let text = match read_text(&entry.path) {
        Ok(Ok(text)) => text,
        // A file named directly that cannot be searched is an error.
        Ok(Err(_)) if entry.depth == 0 => {
            let msg = format!("{} is binary or not UTF-8", entry.rel);
            return Err(JtError::refused("BINARY", msg, "jt info  (see what it is)"));
        }
        Err(e) if entry.depth == 0 => return Err(e),
        Err(e) => {
            work.warnings.push(format!("warning: skipped: {}", e.msg));
            return Ok(work);
        }
        Ok(Err(text_file)) => {
            work.unreadable += usize::from(text_file);
            return Ok(work);
        }
    };
    let lines: Vec<&str> = text.trim_start_matches(BOM).lines().collect();
    let hits: Vec<usize> = (0..lines.len()).filter(|&i| re.is_match(lines[i])).collect();
    if args.files {
        if !hits.is_empty() {
            work.push(entry.rel.clone(), shown);
        }
        return Ok(work);
    }
    let mut next = 0;
    for &hit in &hits {
        let from = hit.saturating_sub(args.context).max(next);
        let to = hit.saturating_add(args.context).saturating_add(1).min(lines.len());
        for (i, line) in lines.iter().enumerate().take(to).skip(from) {
            let (a, b) = if hits.binary_search(&i).is_ok() { (':', ':') } else { ('-', '-') };
            let at = re.find(line).map_or(0, |m| m.start());
            let rendered = format!("{}{a}{}{b} {}", entry.rel, i + 1, clip_at(line, at));
            work.push(rendered, shown);
        }
        next = next.max(to);
    }
    Ok(work)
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
    let mut entries = Vec::new();
    for path in &args.paths {
        entries.extend(walk(g, path, Options { hidden: true, ..Options::default() })?);
    }
    // Overlapping paths must not report a file twice.
    let mut seen = HashSet::new();
    entries.retain(|e| seen.insert(e.rel.clone()));
    entries.retain(|entry| {
        let skipped = entry.is_dir || (entry.is_link && entry.depth > 0);
        !skipped
            && !excluded(&entry.rel)
            && !filter
                .as_ref()
                .is_some_and(|f| !args.paths.iter().any(|p| f.matches(&entry.rel, p)))
    });
    let shown = g.offset.saturating_add(g.limit.get());
    let works = parallel::map(&entries, |entry| search(entry, &args, &re, shown));

    let (mut out, mut unreadable) = (Vec::new(), 0);
    for work in works {
        let work = work?;
        for warning in work.warnings {
            eprintln!("{warning}");
        }
        unreadable += work.unreadable;
        for line in work.lines {
            if out.len() >= shown {
                out.push(String::new());
            } else {
                out.push(line);
            }
        }
        out.extend((0..work.extra).map(|_| String::new()));
    }
    let found = !out.is_empty();
    if unreadable > 0 {
        out.push(format!("{unreadable} files skipped (not UTF-8)"));
    }
    Ok(Found::new(out, found))
}
