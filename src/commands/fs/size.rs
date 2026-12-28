//! Show what takes the space in a directory.
use std::path::Path;

use super::io;
use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {
    #[arg(default_value = ".")]
    dir: String,
}

/// Bytes below `path`; links are not followed, ignored files count.
/// A stack rather than recursion, so depth cannot overflow.
fn total(path: &Path) -> u64 {
    let skipped = |p: &Path, e: std::io::Error| eprintln!("warning: skipped: {}: {e}", p.display());
    match path.symlink_metadata() {
        Ok(meta) if meta.is_dir() => {}
        Ok(meta) => return meta.len(),
        Err(e) => {
            skipped(path, e);
            return 0;
        }
    }
    let mut todo = vec![path.to_path_buf()];
    let mut sum = 0;
    while let Some(dir) = todo.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) => {
                skipped(&dir, e);
                continue;
            }
        };
        for entry in entries.flatten() {
            match entry.metadata() {
                Ok(meta) if meta.is_dir() => todo.push(entry.path()),
                Ok(meta) => sum += meta.len(),
                Err(e) => skipped(&entry.path(), e),
            }
        }
    }
    sum
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let entries =
        std::fs::read_dir(g.root.join(&args.dir)).map_err(|e| io("READ", &args.dir, e))?;
    let mut sizes: Vec<(u64, String)> = entries
        .flatten()
        .map(|e| {
            let slash = if e.file_type().is_ok_and(|t| t.is_dir()) { "/" } else { "" };
            (total(&e.path()), format!("{}{slash}", e.file_name().to_string_lossy()))
        })
        .collect();
    sizes.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let sum: u64 = sizes.iter().map(|s| s.0).sum();
    let mut lines = vec![format!("{sum} total")];
    lines.extend(sizes.into_iter().map(|(bytes, name)| format!("{bytes} {name}")));
    Ok(lines.into())
}
