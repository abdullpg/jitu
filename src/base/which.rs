//! Find a program on PATH.
use std::path::{Path, PathBuf};

#[cfg(unix)]
fn runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn runnable(path: &Path) -> bool {
    path.is_file()
}

/// A name with a separator is looked up from `root`, any other name on PATH.
/// Windows only finds `.exe` by itself; `npm`, `pnpm` and friends are `.cmd`.
pub fn which(program: &str, root: &Path) -> Option<PathBuf> {
    let dirs: Vec<PathBuf> = if program.contains(['/', '\\']) {
        vec![root.to_path_buf()]
    } else {
        std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default()
    };
    let endings: &[&str] = match cfg!(windows) && Path::new(program).extension().is_none() {
        true => &[".exe", ".cmd", ".bat"],
        false => &[""],
    };
    dirs.iter()
        .flat_map(|d| endings.iter().map(move |end| d.join(format!("{program}{end}"))))
        .find(|candidate| runnable(candidate))
}
