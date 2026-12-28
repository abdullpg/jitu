//! Run another program and keep only what matters from its output.
pub mod sleep;

use std::fs::File;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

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
    /// Program and its arguments, after `--`
    #[arg(required = true, last = true)]
    command: Vec<String>,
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
    let mut lines = vec![format!("exit {code} | {} lines | log: {}", all.len(), path.display())];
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
