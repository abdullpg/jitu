//! Remove files and directories, previewing first.
use super::{clean, guard, io};
use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {
    /// Files or directories
    #[arg(required = true)]
    paths: Vec<String>,
    /// Remove directories and their contents
    #[arg(short, long)]
    recursive: bool,
    /// Remove (without this it is only a preview)
    #[arg(long)]
    write: bool,
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    // Every target is checked before the first one is removed.
    let mut targets = Vec::new();
    for name in &args.paths {
        if name.is_empty() {
            return Err(JtError::usage("empty path", "name what to remove"));
        }
        let path = clean(&g.root.join(name));
        let meta = path.symlink_metadata().map_err(|e| io("NOT_FOUND", name, e))?;
        guard(name, &path, g, "removed")?;
        if meta.is_dir() && !args.recursive {
            let msg = format!("{name} is a directory; nothing was removed");
            return Err(JtError::refused(
                "DIRECTORY",
                msg,
                "add -r to remove it with its contents",
            ));
        }
        if !targets.iter().any(|(_, seen, _)| *seen == path) {
            targets.push((name, path, meta));
        }
    }
    let mut lines = Vec::new();
    if !args.write {
        lines.push(format!("{} to remove. Add --write to apply.", targets.len()));
    }
    let mut done: Vec<&str> = Vec::new();
    for (name, path, meta) in targets {
        if args.write {
            // A link is removed itself; what it points to stays.
            if meta.is_dir() {
                std::fs::remove_dir_all(&path)
            } else {
                std::fs::remove_file(&path).or_else(|e| std::fs::remove_dir(&path).map_err(|_| e))
            }
            .map_err(|e| {
                let msg = format!("{name}: {e}; already removed: [{}]", done.join(", "));
                JtError::io("PARTIAL", msg, "check what is left, then run again")
            })?;
            done.push(name);
        }
        let kind = if meta.is_dir() { "/" } else { "" };
        lines.push(format!("{}{name}{kind}", if args.write { "removed " } else { "" }));
    }
    Ok(lines.into())
}
