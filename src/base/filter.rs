use globset::{GlobBuilder, GlobMatcher};

use super::error::JtError;

/// A glob without `/` matches file names, with `/` the relative path.
pub struct Filter {
    matcher: GlobMatcher,
    by_path: bool,
}

impl Filter {
    pub fn new(glob: &str) -> Result<Self, JtError> {
        // Accept Windows separators in path globs.
        let glob = if cfg!(windows) { glob.replace('\\', "/") } else { glob.to_string() };
        let matcher = GlobBuilder::new(&glob)
            .literal_separator(true)
            .build()
            .map_err(|e| JtError::usage(e.to_string(), "jt find \"*.rs\""))?
            .compile_matcher();
        Ok(Self { matcher, by_path: glob.contains('/') })
    }

    pub fn matches(&self, rel: &str) -> bool {
        let name = rel.rsplit('/').next().unwrap_or(rel);
        self.matcher.is_match(if self.by_path { rel } else { name })
    }
}
