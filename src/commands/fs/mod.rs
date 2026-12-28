//! Commands that work on the file tree.
pub mod cp;
pub mod find;
pub mod has;
pub mod info;
pub mod ls;
pub mod mkdir;
pub mod rm;
pub mod size;

use std::path::{Component, Path, PathBuf};

use crate::base::error::JtError;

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
