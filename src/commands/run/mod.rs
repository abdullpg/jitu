//! Run another program and keep only what matters from its output.
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use regex::Regex;

use crate::base::error::JtError;
use crate::base::output::{clip, Found, Global};

#[derive(clap::Args)]
pub struct Args {
    /// Lines to keep from the end of the output
    #[arg(long, default_value_t = 20)]
    tail: usize,
    /// Program and its arguments, after `--`
    #[arg(required = true, last = true)]
    command: Vec<String>,
}

const NOTABLE: &str = r"(?i)\b(errors?|warnings?|failed|failure|panicked|exception)\b|error\[";

/// Success summaries such as "0 failed" are not findings.
const CLEAN: &str = r"(?i)\b0 (errors?|warnings?|failed|failures?)\b";

/// Windows only finds `.exe` by itself; `npm`, `pnpm` and friends are `.cmd`.
fn resolve(program: &str, root: &Path) -> PathBuf {
    let plain = PathBuf::from(program);
    if !cfg!(windows) || plain.extension().is_some() {
        return plain;
    }
    let dirs: Vec<PathBuf> = if program.contains(['/', '\\']) {
        vec![root.to_path_buf()]
    } else {
        std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default()
    };
    dirs.iter()
        .flat_map(|d| ["exe", "cmd", "bat"].map(|ext| d.join(program).with_extension(ext)))
        .find(|candidate| candidate.is_file())
        .unwrap_or(plain)
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let fail = |e: std::io::Error| JtError::io("LOG", e.to_string(), "check the temp directory");
    let log = tempfile::Builder::new().prefix("jt-run-").suffix(".log").tempfile().map_err(fail)?;
    let (_, path) = log.keep().map_err(|e| fail(e.error))?;
    // One shared handle keeps stdout and stderr in the order they were written.
    let out = File::options().append(true).open(&path).map_err(fail)?;
    let err = out.try_clone().map_err(fail)?;

    let status = Command::new(resolve(&args.command[0], &g.root))
        .args(&args.command[1..])
        .current_dir(&g.root)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .status()
        .map_err(|e| {
            let msg = format!("{}: {e}", args.command[0]);
            JtError::io("SPAWN", msg, "check that the program is installed and on PATH")
        })?;

    let bytes = std::fs::read(&path).map_err(fail)?;
    let ansi = Regex::new(r"\x1b\[[0-9;?]*[A-Za-z]").expect("valid pattern");
    let text = ansi.replace_all(&String::from_utf8_lossy(&bytes), "").into_owned();
    let all: Vec<&str> = text.lines().collect();
    let notable = Regex::new(NOTABLE).expect("valid pattern");

    let clean = Regex::new(CLEAN).expect("valid pattern");

    let code = status.code().and_then(|c| u8::try_from(c).ok()).unwrap_or(1);
    let mut lines = vec![format!("exit {code} | {} lines | log: {}", all.len(), path.display())];
    let tail_from = all.len().saturating_sub(args.tail);
    // Room left for matches so the tail is never cut off by --limit.
    let room = g.limit.get().saturating_sub(args.tail + 3);
    let mut keep = vec![false; tail_from];
    for i in 0..tail_from {
        if notable.is_match(&clean.replace_all(all[i], "")) {
            keep[i..(i + 3).min(tail_from)].fill(true);
        }
    }
    let matched: Vec<usize> = (0..tail_from).filter(|&i| keep[i]).collect();
    lines.extend(matched.iter().take(room).map(|&i| format!("{}: {}", i + 1, clip(all[i]))));
    if matched.len() > room {
        lines.push(format!("({} more matching lines in the log)", matched.len() - room));
    }
    if tail_from < all.len() {
        lines.push("-- tail --".to_string());
        lines.extend(all[tail_from..].iter().map(|l| clip(l)));
    }
    Ok(Found { lines, exit: code })
}
