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
        // An empty or "." entry would pick up programs planted in the current folder.
        let path = std::env::var_os("PATH").unwrap_or_default();
        std::env::split_paths(&path).filter(|d| d.is_absolute()).collect()
    };
    let ext = Path::new(program).extension().map(|e| e.to_ascii_lowercase());
    let endings: &[&str] = match ext.as_ref().and_then(|e| e.to_str()) {
        _ if !cfg!(windows) => &[""],
        Some("exe" | "cmd" | "bat") => &[""],
        None => &[".exe", ".cmd", ".bat"],
        Some(_) => &[".exe", ".cmd", ".bat", ""],
    };
    dirs.iter()
        .flat_map(|d| endings.iter().map(move |end| d.join(format!("{program}{end}"))))
        .find(|candidate| runnable(candidate))
}
