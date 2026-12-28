use std::io::Write;
use std::path::Path;

use regex::{Regex, RegexBuilder};

use super::error::JtError;

pub const BOM: char = '\u{feff}';

fn build(source: &str, ignore_case: bool) -> Result<Regex, JtError> {
    RegexBuilder::new(source)
        .case_insensitive(ignore_case)
        .multi_line(true)
        .crlf(true)
        .build()
        .map_err(|e| {
            let reason = e.to_string().lines().last().unwrap_or_default().to_string();
            JtError::usage(reason, "drop --regex to search for the text as is")
        })
}

/// Literal unless `regex`; `^` and `$` are per line (LF or CRLF).
pub fn matcher(pattern: &str, regex: bool, ignore_case: bool) -> Result<Regex, JtError> {
    let source = if regex { pattern.to_string() } else { regex::escape(pattern) };
    build(&source, ignore_case)
}

/// Literal matcher whose line breaks match both LF and CRLF.
pub fn any_newline(pattern: &str) -> Result<Regex, JtError> {
    let lines: Vec<String> =
        pattern.split('\n').map(|l| regex::escape(l.strip_suffix('\r').unwrap_or(l))).collect();
    build(&lines.join(r"\r?\n"), false)
}

/// `None` means binary or not UTF-8. A BOM is kept.
pub fn read_utf8(path: &Path) -> Result<Option<String>, JtError> {
    let bytes = std::fs::read(path).map_err(|e| {
        JtError::io("READ", format!("{}: {e}", path.display()), "check the path and permissions")
    })?;
    Ok(String::from_utf8(bytes).ok().filter(|s| !s.contains('\0')))
}

/// Create or atomically replace a file, keeping its permissions.
pub fn write_atomic(path: &Path, content: &str) -> std::io::Result<()> {
    if !path.exists() {
        return std::fs::write(path, content);
    }
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(content.as_bytes())?;
    temp.as_file().set_permissions(std::fs::metadata(path)?.permissions())?;
    temp.persist(path)?;
    Ok(())
}
