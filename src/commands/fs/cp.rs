//! Copy files and directories without overwriting by accident.
use std::path::{Path, PathBuf};

use super::{absolute, clean, io};
use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {
    from: String,
    /// An existing directory receives the source inside it
    to: String,
    /// Copy a directory and its contents
    #[arg(short, long)]
    recursive: bool,
    /// Overwrite existing files
    #[arg(short, long)]
    force: bool,
}

fn same_file(a: &Path, b: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(a), Ok(b)) = (a.metadata(), b.metadata()) {
            return (a.dev(), a.ino()) == (b.dev(), b.ino());
        }
    }
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// List what would be copied; links inside a directory are not followed.
/// A stack rather than recursion, so depth cannot overflow.
fn plan(
    from: &Path,
    to: &Path,
    dirs: &mut Vec<PathBuf>,
    files: &mut Vec<(PathBuf, PathBuf)>,
) -> std::io::Result<()> {
    let mut todo = vec![(from.to_path_buf(), to.to_path_buf())];
    while let Some((from, to)) = todo.pop() {
        if !from.is_dir() {
            files.push((from, to));
            continue;
        }
        for entry in std::fs::read_dir(&from)? {
            let entry = entry?;
            if entry.file_type()?.is_symlink() {
                eprintln!("warning: skipped link: {}", entry.path().display());
                continue;
            }
            todo.push((entry.path(), to.join(entry.file_name())));
        }
        dirs.push(to);
    }
    Ok(())
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    if args.from.is_empty() || args.to.is_empty() {
        return Err(JtError::usage("empty path", "jt cp <from> <to>"));
    }
    let from = clean(&g.root.join(&args.from));
    let mut to = clean(&g.root.join(&args.to));
    let meta = from.metadata().map_err(|e| io("NOT_FOUND", &args.from, e))?;
    if meta.is_dir() && !args.recursive {
        let msg = format!("{} is a directory", args.from);
        return Err(JtError::refused("DIRECTORY", msg, "add -r to copy it"));
    }
    if args.to.ends_with(['/', '\\']) && !to.is_dir() && !meta.is_dir() {
        let e = std::io::Error::from(std::io::ErrorKind::NotFound);
        return Err(io("NOT_FOUND", &args.to, e));
    }
    if to.is_dir() {
        if let Some(name) = from.file_name() {
            to.push(name);
        }
    }
    let source = from.canonicalize().map_err(|e| io("READ", &args.from, e))?;
    if absolute(&to).map_err(|e| io("WRITE", &args.to, e))?.starts_with(&source) {
        let msg = "the destination is the source or inside it";
        return Err(JtError::refused("SAME", msg, "copy to a separate place"));
    }
    let (mut dirs, mut files) = (Vec::new(), Vec::new());
    plan(&from, &to, &mut dirs, &mut files).map_err(|e| io("READ", &args.from, e))?;
    // All destinations are checked before the first byte is written.
    for (source, target) in &files {
        let shown = target.display();
        if same_file(source, target) {
            let msg = format!("{shown} is the same file as the source");
            return Err(JtError::refused("SAME", msg, "copy to a separate place"));
        }
        let meta = target.symlink_metadata();
        if meta.as_ref().is_ok_and(|m| m.is_symlink()) {
            let msg = format!("{shown} is a link");
            return Err(JtError::refused("LINK", msg, "remove the link or choose another name"));
        }
        if meta.is_ok() && !args.force {
            let msg = format!("{shown} exists; nothing was copied");
            return Err(JtError::refused("EXISTS", msg, "add --force to overwrite"));
        }
    }
    // A link already inside the destination would lead the copy elsewhere.
    for dir in &dirs {
        if dir.symlink_metadata().is_ok_and(|m| m.is_symlink()) {
            let msg = format!("{} is a link; nothing was copied", dir.display());
            return Err(JtError::refused("LINK", msg, "remove the link or choose another name"));
        }
    }
    for dir in &dirs {
        std::fs::create_dir_all(dir).map_err(|e| io("WRITE", &args.to, e))?;
    }
    for (source, target) in &files {
        std::fs::copy(source, target).map_err(|e| io("WRITE", &args.to, e))?;
    }
    Ok(vec![format!("copied {} files to {}", files.len(), args.to)].into())
}
