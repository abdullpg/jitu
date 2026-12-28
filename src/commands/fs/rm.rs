//! Remove files and directories, previewing first.
use std::path::{Component, Path, PathBuf, Prefix};

use super::{absolute, clean, home, io};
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

/// Refuse what no agent should delete: a drive root, `.git`, or anything
/// holding the working directory, `--root` or the home folder.
fn check(name: &str, path: &Path, g: &Global) -> Result<(), JtError> {
    let full = absolute(path).map_err(|e| io("REMOVE", name, e))?;
    let protected = [Some(PathBuf::from(".")), Some(g.root.clone()), home()];
    let holds = protected
        .iter()
        .flatten()
        .filter_map(|p| p.canonicalize().ok())
        .any(|p| p.starts_with(&full));
    // The same disk reached through a share does not compare equal, so a share
    // path is only allowed while working on that share.
    let share = |p: &Path| match p.components().next() {
        Some(Component::Prefix(x)) => match x.kind() {
            Prefix::UNC(host, name) | Prefix::VerbatimUNC(host, name) => {
                Some((host.to_ascii_lowercase(), name.to_ascii_lowercase()))
            }
            _ => None,
        },
        _ => None,
    };
    let here = Path::new(".").canonicalize().ok();
    let foreign = share(&full).is_some() && here.as_deref().and_then(share) != share(&full);
    let in_git = full.components().any(|c| c.as_os_str().eq_ignore_ascii_case(".git"));
    if holds || foreign || in_git || full.parent().is_none() {
        let msg = format!("{name} is protected; nothing was removed");
        return Err(JtError::refused("PROTECTED", msg, "name the files inside it instead"));
    }
    Ok(())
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
        check(name, &path, g)?;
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
