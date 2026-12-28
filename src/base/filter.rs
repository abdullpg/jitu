use globset::{GlobBuilder, GlobMatcher};

use super::error::JtError;

/// A glob without `/` matches file names, with `/` the relative path.
pub struct Filter {
    /// The glob as written, and with `[` `]` taken literally (`app/[id]`).
    matchers: Vec<GlobMatcher>,
    by_path: bool,
}

impl Filter {
    pub fn new(glob: &str) -> Result<Self, JtError> {
        // Accept Windows separators in path globs.
        let glob = if cfg!(windows) { glob.replace('\\', "/") } else { glob.to_string() };
        let glob = glob.strip_prefix("./").unwrap_or(&glob);
        let build = |g: &str| {
            GlobBuilder::new(g)
                .literal_separator(true)
                .build()
                .map(|built| built.compile_matcher())
                .map_err(|e| JtError::usage(e.to_string(), "jt find \"*.rs\""))
        };
        let mut matchers = vec![build(glob)?];
        if glob.contains('[') {
            let literal: String = glob
                .chars()
                .map(|c| match c {
                    '[' => "[[]".to_string(),
                    ']' => "[]]".to_string(),
                    c => c.to_string(),
                })
                .collect();
            matchers.push(build(&literal)?);
        }
        Ok(Self { matchers, by_path: glob.contains('/') })
    }

    /// `rel` is relative to the root, `start` is the folder being searched.
    pub fn matches(&self, rel: &str, start: &str) -> bool {
        let name = rel.rsplit('/').next().unwrap_or(rel);
        let start = start.trim_start_matches("./").trim_end_matches(['/', '\\']);
        let below = rel.strip_prefix(start).and_then(|r| r.strip_prefix('/'));
        let targets = if self.by_path { [Some(rel), below] } else { [Some(name), None] };
        targets.iter().flatten().any(|t| self.matchers.iter().any(|m| m.is_match(t)))
    }
}
