//! Stop processes by id, previewing first.
use std::process::Command;

use super::ps;
use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {
    /// Process ids, as shown by `jt ps`
    #[arg(required = true)]
    pids: Vec<u32>,
    /// Kill (without this it is only a preview)
    #[arg(long)]
    write: bool,
    /// Use SIGKILL; Windows always forces
    #[arg(short, long)]
    force: bool,
}

pub fn run(args: Args, _: &Global) -> Result<Found, JtError> {
    // 0, 1 and 4 are the system itself on Unix and Windows.
    if let Some(pid) = args.pids.iter().find(|&&p| p <= 4 || p == std::process::id()) {
        let msg = format!("refusing to kill process {pid}");
        return Err(JtError::refused("PROTECTED", msg, "jt ps <name>"));
    }
    let running = ps::list()?;
    let mut targets = Vec::new();
    for &pid in &args.pids {
        let found = running
            .iter()
            .find(|p| p.pid == pid)
            .ok_or_else(|| JtError::io("NOT_FOUND", format!("no process {pid}"), "jt ps <name>"))?;
        if !targets.iter().any(|t: &&ps::Process| t.pid == pid) {
            targets.push(found);
        }
    }
    let mut lines = Vec::new();
    if !args.write {
        lines.push(format!("{} to kill. Add --write to apply.", targets.len()));
    }
    for target in targets {
        let (pid, name) = (target.pid.to_string(), &target.name);
        if args.write {
            let mut command = if cfg!(windows) {
                let mut c = Command::new("taskkill");
                c.args(["/F", "/PID", &pid]);
                c
            } else {
                let mut c = Command::new("kill");
                c.args([if args.force { "-KILL" } else { "-TERM" }, &pid]);
                c
            };
            if !command.output().is_ok_and(|o| o.status.success()) {
                let done = lines.join(", ");
                let msg = format!("could not kill {pid} {name}; already done: [{done}]");
                return Err(JtError::io("KILL", msg, "check permissions, or add --force"));
            }
            lines.push(format!("killed {pid} {name}"));
        } else {
            lines.push(format!("{pid} {name}"));
        }
    }
    Ok(lines.into())
}
