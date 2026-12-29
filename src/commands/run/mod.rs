//! Run another program and keep only what matters from its output.
pub mod sleep;

use std::fs::File;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use regex::Regex;

use crate::base::error::JtError;
use crate::base::output::{clip, Found, Global};
use crate::base::which::which;
use crate::commands::proc::{kill_tree, own_group};

#[derive(clap::Args)]
pub struct Args {
    /// Lines to keep from the end of the output
    #[arg(long, default_value_t = 20)]
    tail: usize,
    /// Stop the program and what it started after this many seconds
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..=86400))]
    timeout: Option<u64>,
    /// Set a variable for the program, NAME=value; repeatable
    #[arg(long)]
    env: Vec<String>,
    /// Remove all saved jt run logs from the temp folder, then run if a command is given
    #[arg(long)]
    clear_logs: bool,
    /// Program and its arguments, after `--`
    #[arg(required_unless_present = "clear_logs", last = true)]
    command: Vec<String>,
}

const LOG_PREFIX: &str = "jt-run-";
const LOG_MAX_AGE: Duration = Duration::from_secs(24 * 60 * 60);

/// Saved `jt run` logs in the temp folder. Nothing else there is touched.
fn log_files() -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else { return Vec::new() };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(LOG_PREFIX) && n.ends_with(".log"))
        })
        .collect()
}

fn expired(now: SystemTime, modified: SystemTime) -> bool {
    now.duration_since(modified).is_ok_and(|age| age > LOG_MAX_AGE)
}

/// Drop logs older than a day so the temp folder does not grow forever.
fn prune_logs() {
    let now = SystemTime::now();
    for path in log_files() {
        let old = path
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .is_some_and(|modified| expired(now, modified));
        if old {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn clear_logs() -> (usize, usize) {
    let files = log_files();
    let total = files.len();
    let removed = files.into_iter().filter(|p| std::fs::remove_file(p).is_ok()).count();
    (removed, total)
}

const NOTABLE: &str = concat!(
    r"(?i)\b(errors?|warnings?|failed|failure|failing|panicked|exception)\b|error\[",
    r"|(?-i:\bFAIL\b|\w+(Error|Exception)\b)|npm ERR!|undefined reference|segmentation fault",
    r"|command not found|^Traceback|^panic:|^fatal:|^E\s+assert|^\S+\.go:\d+:\d+:",
);

/// Clean summaries and names that merely contain a keyword are not findings.
const CLEAN: &str = concat!(
    r"(?i)\b(0|no) (errors?|warnings?|failed|failures?)\b",
    r"|\b(errors?|warnings?|failed|failures?)\s*[:=]\s*0\b",
    r"|^test .* \.\.\. ok$|^\s*Compiling .*",
);

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let vars = args
        .env
        .iter()
        .map(|pair| {
            pair.split_once('=').filter(|(name, _)| !name.is_empty()).ok_or_else(|| {
                JtError::usage(format!("not NAME=value: {pair}"), "jt run --env A=1 -- program")
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let cleared = if args.clear_logs {
        let (removed, total) = clear_logs();
        let msg = format!("removed {removed} of {total} jt-run logs");
        if args.command.is_empty() {
            return Ok(Found { lines: vec![msg], exit: 0 });
        }
        Some(msg)
    } else {
        None
    };
    prune_logs();
    let fail = |e: std::io::Error| JtError::io("LOG", e.to_string(), "check the temp directory");
    let log = tempfile::Builder::new().prefix("jt-run-").suffix(".log").tempfile().map_err(fail)?;
    let (_, path) = log.keep().map_err(|e| fail(e.error))?;
    // One shared handle keeps stdout and stderr in the order they were written.
    let out = File::options().append(true).open(&path).map_err(fail)?;
    let err = out.try_clone().map_err(fail)?;

    // Elsewhere the system finds programs itself; Windows needs the `.cmd` spelled out.
    let program = which(&args.command[0], &g.root).filter(|_| cfg!(windows));
    let spawn_failed = |e: std::io::Error| {
        let msg = format!("{}: {e}", args.command[0]);
        JtError::io("SPAWN", msg, "check that the program is installed and on PATH")
    };
    let mut command = Command::new(program.unwrap_or_else(|| (&args.command[0]).into()));
    command
        .args(&args.command[1..])
        .current_dir(&g.root)
        .envs(vars)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err);
    // shortcut: with --timeout on Unix, Ctrl-C no longer reaches the program.
    if args.timeout.is_some() {
        own_group(&mut command);
    }
    let mut child = command.spawn().map_err(spawn_failed)?;
    let deadline = args.timeout.map(|s| Instant::now() + Duration::from_secs(s));
    let mut timed_out = false;
    let status = loop {
        let Some(deadline) = deadline else {
            break child.wait().map_err(spawn_failed)?;
        };
        if let Some(status) = child.try_wait().map_err(spawn_failed)? {
            break status;
        }
        if Instant::now() >= deadline {
            kill_tree(&mut child);
            timed_out = true;
            break child.wait().map_err(spawn_failed)?;
        }
        std::thread::sleep(Duration::from_millis(20));
    };

    let bytes = std::fs::read(&path).map_err(fail)?;
    let ansi = Regex::new(r"\x1b\[[0-9;?]*[A-Za-z]").expect("valid pattern");
    let text = ansi.replace_all(&String::from_utf8_lossy(&bytes), "").into_owned();
    // Progress bars redraw with "\r"; only the last state of a line matters.
    let all: Vec<&str> = text
        .lines()
        .map(|l| l.rsplit('\r').find(|part| !part.trim().is_empty()).unwrap_or(""))
        .collect();
    let notable = Regex::new(NOTABLE).expect("valid pattern");

    let clean = Regex::new(CLEAN).expect("valid pattern");

    // 124 is what `timeout` reports.
    let code = status.code().and_then(|c| u8::try_from(c).ok()).unwrap_or(1);
    let code = if timed_out { 124 } else { code };
    let mut lines = Vec::new();
    lines.extend(cleared);
    lines.push(format!("exit {code} | {} lines | log: {}", all.len(), path.display()));
    if timed_out {
        lines.push(format!("timed out after {}s", args.timeout.unwrap_or_default()));
    }
    // Everything has to fit in --limit: paging would run the program again.
    let spare = g.limit.get().saturating_sub(lines.len() + 1);
    let tail_from = all.len() - args.tail.min(spare.saturating_sub(1)).min(all.len());
    // One line stays free for "more matching lines".
    let room = spare.saturating_sub(all.len() - tail_from + 1);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logs_expire_after_a_day() {
        let now = SystemTime::now();
        assert!(expired(now, now - Duration::from_secs(25 * 60 * 60)));
        assert!(!expired(now, now - Duration::from_secs(60)));
        assert!(!expired(now, now + Duration::from_secs(60)));
    }
}
