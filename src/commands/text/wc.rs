//! Count lines and bytes.
use crate::base::error::JtError;
use crate::base::output::{Found, Global};
use crate::base::parallel;
use crate::base::walk::{walk, Entry, Options};

#[derive(clap::Args)]
pub struct Args {
    /// Files or directories
    #[arg(required = true)]
    paths: Vec<String>,
}

fn count(entry: &Entry) -> Result<(usize, usize), JtError> {
    let data = std::fs::read(&entry.path).map_err(|e| {
        JtError::io("READ", format!("{}: {e}", entry.rel), "check the file permissions")
    })?;
    // A last line without a newline still counts, as in `read`.
    let lines = data.split_inclusive(|&b| b == b'\n').count();
    Ok((lines, data.len()))
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let mut entries = Vec::new();
    for path in &args.paths {
        let found = walk(g, path, Options { hidden: true, ..Options::default() })?;
        entries.extend(
            found.into_iter().filter(|entry| !(entry.is_dir || (entry.is_link && entry.depth > 0))),
        );
    }
    let counts = parallel::map(&entries, count);
    let mut out = Vec::new();
    let (mut lines, mut bytes) = (0, 0);
    for (entry, count) in entries.iter().zip(counts) {
        let (n, size) = count?;
        lines += n;
        bytes += size;
        out.push(format!("{n} {size} {}", entry.rel));
    }
    if out.len() > 1 {
        out.push(format!("{lines} {bytes} total"));
    }
    Ok(out.into())
}
