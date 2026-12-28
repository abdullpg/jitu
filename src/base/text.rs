use std::io::{Read, Write};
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

/// The whole file, or only its start when that already shows it is binary.
fn read_unless_binary(path: &Path) -> Result<Vec<u8>, JtError> {
    let fail = |e: std::io::Error| {
        JtError::io("READ", format!("{}: {e}", path.display()), "check the path and permissions")
    };
    let mut file = std::fs::File::open(path).map_err(fail)?;
    let mut bytes = Vec::new();
    (&mut file).take(8192).read_to_end(&mut bytes).map_err(fail)?;
    let wide = bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]);
    if wide || !bytes.contains(&0) {
        file.read_to_end(&mut bytes).map_err(fail)?;
    }
    Ok(bytes)
}

/// `None` means binary or not UTF-8. A BOM is kept.
pub fn read_utf8(path: &Path) -> Result<Option<String>, JtError> {
    let bytes = read_unless_binary(path)?;
    Ok(String::from_utf8(bytes).ok().filter(|s| !s.contains('\0')))
}

/// For reading only: like `read_utf8`, and UTF-16 with a BOM is decoded.
/// `Err(true)` in the result means a text file in some other encoding.
pub fn read_text(path: &Path) -> Result<Result<String, bool>, JtError> {
    let bytes = read_unless_binary(path)?;
    let wide = match bytes.get(..2) {
        Some([0xff, 0xfe]) => Some(u16::from_le_bytes as fn([u8; 2]) -> u16),
        Some([0xfe, 0xff]) => Some(u16::from_be_bytes as fn([u8; 2]) -> u16),
        _ => None,
    };
    if let Some(unit) = wide {
        let units = bytes[2..].as_chunks::<2>().0.iter().map(|&c| unit(c));
        return Ok(char::decode_utf16(units).collect::<Result<String, _>>().map_err(|_| true));
    }
    if bytes.contains(&0) {
        return Ok(Err(false));
    }
    Ok(String::from_utf8(bytes).map_err(|_| true))
}

/// Git Bash turns an argument like "/api" into "C:/Program Files/Git/api"
/// before jt sees it. Writing or searching that would be silently wrong.
pub fn refuse_msys_path(text: &str) -> Result<(), JtError> {
    let var = |name| std::env::var(name).unwrap_or_default();
    let exe = var("EXEPATH").replace('\\', "/");
    let root = exe.trim_end_matches('/').trim_end_matches("/bin").trim_end_matches("/usr");
    let on = !var("MSYSTEM").is_empty() && std::env::var_os("MSYS_NO_PATHCONV").is_none();
    if on && !root.is_empty() && text.starts_with(&format!("{root}/")) {
        let msg = format!("Git Bash rewrote an argument to {text}");
        return Err(JtError::usage(msg, "prefix the command with MSYS_NO_PATHCONV=1"));
    }
    Ok(())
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
