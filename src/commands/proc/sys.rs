//! One short summary of the machine.
use std::process::Command;

use sysinfo::System;

use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {}

/// Best effort: the graphics adapter names, from the tool each system ships.
fn gpus() -> Vec<String> {
    let (program, args): (&str, &[&str]) = if cfg!(windows) {
        ("powershell", &["-NoProfile", "-Command", "(Get-CimInstance Win32_VideoController).Name"])
    } else if cfg!(target_os = "macos") {
        ("system_profiler", &["SPDisplaysDataType"])
    } else {
        ("lspci", &[])
    };
    let Ok(out) = Command::new(program).args(args).output() else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            if cfg!(windows) {
                Some(line)
            } else if cfg!(target_os = "macos") {
                line.trim().strip_prefix("Chipset Model: ")
            } else {
                line.contains("VGA").then(|| line.rsplit(": ").next()).flatten()
            }
        })
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect()
}

pub fn run(_: Args, _: &Global) -> Result<Found, JtError> {
    let mut system = System::new()
        .map_err(|e| JtError::io("SYS", e.to_string(), "this system is not supported"))?;
    system.refresh_memory();
    let mb = |bytes: u64| bytes / 1024 / 1024;
    let mut lines = vec![
        format!(
            "os: {} ({})",
            System::long_os_version().unwrap_or_else(|_| std::env::consts::OS.into()),
            std::env::consts::ARCH
        ),
        format!("cpus: {}", std::thread::available_parallelism().map_or(1, |n| n.get())),
        format!(
            "ram: {} MB free of {} MB",
            mb(system.available_memory()),
            mb(system.total_memory())
        ),
    ];
    lines.extend(gpus().into_iter().map(|name| format!("gpu: {name}")));
    Ok(lines.into())
}
