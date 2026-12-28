//! List processes, biggest memory first.
use std::process::Command;

use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {
    /// Only names containing this text (any case)
    filter: Option<String>,
}

pub struct Process {
    pub pid: u32,
    pub kb: u64,
    pub name: String,
}

fn parse(line: &str) -> Option<Process> {
    if cfg!(windows) {
        // "name","pid","session","number","12,345 K"
        let fields: Vec<&str> = line.trim().trim_matches('"').split("\",\"").collect();
        let kb: String = fields.get(4)?.chars().filter(char::is_ascii_digit).collect();
        Some(Process {
            pid: fields[1].parse().ok()?,
            kb: kb.parse().unwrap_or(0),
            name: fields[0].into(),
        })
    } else {
        let (pid, rest) = line.trim().split_once(' ')?;
        let (kb, name) = rest.trim_start().split_once(' ')?;
        Some(Process { pid: pid.parse().ok()?, kb: kb.parse().ok()?, name: name.trim().into() })
    }
}

pub fn list() -> Result<Vec<Process>, JtError> {
    let (program, args): (&str, &[&str]) = if cfg!(windows) {
        ("tasklist", &["/FO", "CSV", "/NH"])
    } else {
        ("ps", &["-eo", "pid=,rss=,comm="])
    };
    let out = Command::new(program).args(args).output().ok().filter(|o| o.status.success());
    let out = out.ok_or_else(|| {
        JtError::io("SPAWN", format!("{program} failed"), "check that it is installed")
    })?;
    Ok(String::from_utf8_lossy(&out.stdout).lines().filter_map(parse).collect())
}

pub fn run(args: Args, _: &Global) -> Result<Found, JtError> {
    let filter = args.filter.unwrap_or_default().to_lowercase();
    let mut all = list()?;
    all.retain(|p| p.name.to_lowercase().contains(&filter));
    all.sort_by(|a, b| b.kb.cmp(&a.kb).then(a.pid.cmp(&b.pid)));
    let lines: Vec<String> =
        all.iter().map(|p| format!("{} {}K {}", p.pid, p.kb, p.name)).collect();
    Ok(lines.into())
}
