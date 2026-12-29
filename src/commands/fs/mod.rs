//! Commands that work on the file tree.
pub mod cp;
pub mod find;
pub mod has;
pub mod info;
pub mod ls;
pub mod mkdir;
pub mod mv;
pub mod rm;
pub mod size;

use std::path::{Component, Path, PathBuf, Prefix};

use crate::base::error::JtError;
use crate::base::output::Global;

fn io(code: &'static str, name: &str, e: std::io::Error) -> JtError {
    JtError::io(code, format!("{name}: {e}"), "check the path and permissions")
}

fn home() -> Option<PathBuf> {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(var).map(PathBuf::from)
}

/// Drop `.` and trailing separators, so a link is never followed by "link/".
fn clean(path: &Path) -> PathBuf {
    let out: PathBuf = path.components().filter(|c| *c != Component::CurDir).collect();
    if out.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        out
    }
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

/// Refuse what no agent should remove or move: a drive root, `.git`, or anything
/// holding the working directory, `--root` or the home folder.
fn guard(name: &str, path: &Path, g: &Global, done: &str) -> Result<(), JtError> {
    let full = absolute(path).map_err(|e| io("PATH", name, e))?;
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
        let msg = format!("{name} is protected; nothing was {done}");
        return Err(JtError::refused("PROTECTED", msg, "name the files inside it instead"));
    }
    Ok(())
}

/// Canonical form of a path that may not exist yet; a final link stays a link.
fn absolute(path: &Path) -> std::io::Result<PathBuf> {
    let link = path.symlink_metadata().is_ok_and(|m| m.is_symlink());
    if !link && path.exists() {
        return path.canonicalize();
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => {
            let parent = if parent.as_os_str().is_empty() { Path::new(".") } else { parent };
            Ok(absolute(parent)?.join(name))
        }
        _ => path.canonicalize(),
    }
}
