use std::path::{Path, PathBuf};

use ignore::{WalkBuilder, WalkState};

use super::error::JtError;
use super::output::Global;

pub struct Entry {
    /// Path relative to the root, always with `/`.
    pub rel: String,
    pub path: PathBuf,
    /// Levels below the start; 0 means the start itself (a file).
    pub depth: usize,
    pub is_dir: bool,
    pub is_link: bool,
}

#[derive(Default)]
pub struct Options {
    pub max_depth: Option<usize>,
    pub hidden: bool,
    pub no_ignore: bool,
}

/// Walk `start` (file or directory), sorted by path component.
pub fn walk(g: &Global, start: &str, opt: Options) -> Result<Vec<Entry>, JtError> {
    if start.is_empty() {
        return Err(JtError::usage("empty path", "use \".\" for the current directory"));
    }
    let base = if start == "." { g.root.clone() } else { g.root.join(start) };
    if !base.exists() {
        let msg = format!("no such path: {}", base.display());
        return Err(JtError::io("NOT_FOUND", msg, "jt ls  (see what exists)"));
    }
    let use_ignore = !opt.no_ignore;
    // Outside a git repository a parent's .gitignore must not hide the tree.
    let in_repo =
        base.canonicalize().is_ok_and(|full| full.ancestors().any(|dir| dir.join(".git").exists()));
    let (send, receive) = std::sync::mpsc::channel();
    WalkBuilder::new(&base)
        .max_depth(opt.max_depth)
        .hidden(!opt.hidden)
        .ignore(use_ignore)
        .git_ignore(use_ignore)
        .git_global(use_ignore)
        .git_exclude(use_ignore)
        .parents(use_ignore && in_repo)
        .require_git(false)
        .follow_links(false)
        .filter_entry(|e| e.depth() == 0 || e.file_name() != ".git")
        .build_parallel()
        .run(|| {
            let send = send.clone();
            Box::new(move |entry| {
                match entry {
                    Ok(e) if e.depth() > 0 || !e.path().is_dir() => {
                        let _ = send.send(e);
                    }
                    Ok(_) => {}
                    Err(e) => eprintln!("warning: skipped: {e}"),
                }
                WalkState::Continue
            })
        });
    drop(send);
    // The workers finish in any order; sorting keeps the output stable.
    let mut found: Vec<_> = receive.into_iter().collect();
    found.sort_by(|a, b| a.path().cmp(b.path()));
    Ok(found
        .into_iter()
        .map(|e| Entry {
            rel: relative(&g.root, e.path()),
            depth: e.depth(),
            is_dir: e.file_type().is_some_and(|t| t.is_dir()),
            is_link: e.path_is_symlink(),
            path: e.into_path(),
        })
        .collect())
}

fn relative(root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    rel.components()
        .filter(|c| !matches!(c, std::path::Component::CurDir))
        .collect::<PathBuf>()
        .to_string_lossy()
        .replace('\\', "/")
}
