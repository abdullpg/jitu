//! List outdated packages and upgrade the named ones.
use std::path::Path;
use std::process::{Command, Stdio};

use crate::base::error::JtError;
use crate::base::output::{clip, Found, Global};
use crate::base::which::which;

#[derive(clap::Args)]
pub struct Args {
    /// Packages to upgrade; none lists what is outdated
    names: Vec<String>,
    /// Upgrade (without this it only shows the command)
    #[arg(long)]
    write: bool,
}

/// Program, arguments that list, arguments that upgrade one package.
type Manager = (&'static str, &'static [&'static str], &'static [&'static str]);

const MANAGERS: &[Manager] = &[
    (
        "winget",
        &["upgrade", "--accept-source-agreements"],
        &[
            "upgrade",
            "--exact",
            "--accept-source-agreements",
            "--accept-package-agreements",
            "--disable-interactivity",
            "--id",
        ],
    ),
    ("brew", &["outdated"], &["upgrade"]),
    ("apt-get", &["-s", "upgrade"], &["install", "--only-upgrade", "--no-remove", "-y"]),
    ("dnf", &["check-update"], &["upgrade", "-y"]),
];

/// Never an option, a path, or apt's "name-" (which removes the package).
fn valid(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || "._+-@".contains(c))
        && !name.ends_with('-')
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    if args.write && args.names.is_empty() {
        return Err(JtError::usage("name the packages to upgrade", "jt up  (lists them)"));
    }
    if let Some(bad) = args.names.iter().find(|n| !valid(n)) {
        let msg = format!("not a package name: {bad}");
        return Err(JtError::usage(msg, "jt up  (lists them)"));
    }
    let found = MANAGERS.iter().find_map(|m| which(m.0, Path::new(".")).map(|p| (m, p)));
    let Some((&(name, list, upgrade), program)) = found else {
        let fix = "install winget, brew, apt or dnf";
        return Err(JtError::io("NOT_FOUND", "no package manager found", fix));
    };
    let calls: Vec<Vec<&str>> = if args.names.is_empty() {
        vec![list.to_vec()]
    } else {
        args.names.iter().map(|n| [upgrade, &[n.as_str()]].concat()).collect()
    };
    let (mut lines, mut exit) = (Vec::new(), 0);
    for call in calls {
        if !args.names.is_empty() && !args.write {
            lines.push(format!("would run: {name} {} (add --write)", call.join(" ")));
            continue;
        }
        let out = Command::new(&program)
            .args(&call)
            .current_dir(&g.root)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| JtError::io("SPAWN", format!("{name}: {e}"), "check the installation"))?;
        let text = [out.stdout, out.stderr].concat();
        // Progress bars redraw with "\r"; only the last state matters.
        lines.extend(
            String::from_utf8_lossy(&text)
                .lines()
                .filter_map(|l| l.rsplit('\r').find(|part| !part.trim().is_empty()))
                .map(clip),
        );
        // dnf uses 100 for "updates available".
        if !out.status.success() && out.status.code() != Some(100) {
            exit = 1;
        }
    }
    Ok(Found { lines, exit })
}
