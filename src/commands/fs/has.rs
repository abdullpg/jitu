//! Check that files and programs exist, without reading them.
use std::path::PathBuf;

use crate::base::error::JtError;
use crate::base::output::{Found, Global};
use crate::base::which::which;

#[derive(clap::Args)]
pub struct Args {
    /// Program names, or paths (with "/", "\" or a leading "~")
    #[arg(required = true)]
    names: Vec<String>,
}

fn home() -> Option<PathBuf> {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(var).map(PathBuf::from)
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let mut exit = 0;
    let lines = args
        .names
        .iter()
        .map(|name| {
            // Shells do not expand "~" for every program, PowerShell among them.
            let tilde =
                name.strip_prefix('~').filter(|r| r.is_empty() || r.starts_with(['/', '\\']));
            let found = match tilde {
                Some(rest) => home()
                    .map(|h| h.join(rest.trim_start_matches(['/', '\\'])))
                    .filter(|p| p.exists()),
                None if name.contains(['/', '\\']) => {
                    Some(g.root.join(name)).filter(|p| p.exists())
                }
                None => which(name, &g.root),
            };
            match found {
                Some(path) => format!("ok {name} {}", path.display()),
                None => {
                    exit = 1;
                    format!("missing {name}")
                }
            }
        })
        .collect();
    Ok(Found { lines, exit })
}
