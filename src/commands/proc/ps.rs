//! List processes, biggest memory or most CPU time first.
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {
    /// Only names containing this text (any case)
    filter: Option<String>,
    /// mem = memory now, cpu = CPU seconds used so far
    #[arg(long, default_value = "mem", value_parser = ["mem", "cpu"])]
    sort: String,
}

pub struct Process {
    pub pid: u32,
    pub kb: u64,
    pub cpu_ms: u64,
    pub name: String,
}

pub fn list() -> Result<Vec<Process>, JtError> {
    let mut system = System::new()
        .map_err(|e| JtError::io("PS", e.to_string(), "this system is not supported"))?;
    let wanted = ProcessRefreshKind::nothing()
        .with_memory()
        .with_cpu()
        .with_exe(UpdateKind::Always)
        .without_tasks();
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, wanted);
    let all: Vec<Process> = system
        .processes()
        .values()
        .map(|p| Process {
            pid: p.pid().as_u32(),
            kb: p.memory() / 1024,
            cpu_ms: p.accumulated_cpu_time(),
            // Linux cuts process names at 15 characters; the file name is whole.
            name: p
                .exe()
                .and_then(|e| e.file_name())
                .unwrap_or(p.name())
                .to_string_lossy()
                .into_owned(),
        })
        .collect();
    if all.is_empty() {
        return Err(JtError::io("PS", "cannot list processes", "check permissions"));
    }
    Ok(all)
}

pub fn run(args: Args, _: &Global) -> Result<Found, JtError> {
    let filter = args.filter.unwrap_or_default().to_lowercase();
    let mut all = list()?;
    all.retain(|p| p.name.to_lowercase().contains(&filter));
    let cpu = args.sort == "cpu";
    let key = |p: &Process| if cpu { p.cpu_ms } else { p.kb };
    all.sort_by(|a, b| key(b).cmp(&key(a)).then(a.pid.cmp(&b.pid)));
    let lines: Vec<String> = all
        .iter()
        .map(|p| format!("{} {}MB {:.1}s {}", p.pid, p.kb / 1024, p.cpu_ms as f64 / 1000.0, p.name))
        .collect();
    Ok(lines.into())
}
