//! Move or rename files and directories without overwriting by accident.
use super::{absolute, clean, cp, guard, io, same_file};
use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {
    from: String,
    /// An existing directory receives the source inside it
    to: String,
    /// Overwrite an existing destination file
    #[arg(short, long)]
    force: bool,
}

fn cross_device(e: &std::io::Error) -> bool {
    #[cfg(unix)]
    {
        e.raw_os_error() == Some(18) // EXDEV
    }
    #[cfg(windows)]
    {
        e.raw_os_error() == Some(17) // ERROR_NOT_SAME_DEVICE
    }
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    if args.from.is_empty() || args.to.is_empty() {
        return Err(JtError::usage("empty path", "jt mv <from> <to>"));
    }
    let from = clean(&g.root.join(&args.from));
    let mut to = clean(&g.root.join(&args.to));
    let meta = from.symlink_metadata().map_err(|e| io("NOT_FOUND", &args.from, e))?;
    guard(&args.from, &from, g, "moved")?;
    if args.to.ends_with(['/', '\\']) && !to.is_dir() && !meta.is_dir() {
        let e = std::io::Error::from(std::io::ErrorKind::NotFound);
        return Err(io("NOT_FOUND", &args.to, e));
    }
    if to.is_dir() {
        if let Some(name) = from.file_name() {
            to.push(name);
        }
    }
    let source = from.canonicalize().map_err(|e| io("READ", &args.from, e))?;
    if absolute(&to).map_err(|e| io("WRITE", &args.to, e))?.starts_with(&source) {
        let msg = "the destination is the source or inside it";
        return Err(JtError::refused("SAME", msg, "move to a separate place"));
    }
    if same_file(&from, &to) {
        let msg = format!("{} and {} are the same file; nothing was moved", args.from, args.to);
        return Err(JtError::refused("SAME", msg, "move to a separate place"));
    }
    if let Ok(existing) = to.symlink_metadata() {
        if existing.is_dir() {
            let msg = format!("{} is a directory; nothing was moved", args.to);
            return Err(JtError::refused("DIRECTORY", msg, "choose another name"));
        }
        if !args.force {
            let msg = format!("{} exists; nothing was moved", args.to);
            return Err(JtError::refused("EXISTS", msg, "add --force to overwrite"));
        }
    }
    if let Err(e) = std::fs::rename(&from, &to) {
        if !cross_device(&e) {
            return Err(io("MOVE", &args.from, e));
        }
        // rename cannot cross disks: copy first, then remove the source.
        cp::run(
            cp::Args {
                from: args.from.clone(),
                to: args.to.clone(),
                recursive: true,
                force: args.force,
            },
            g,
        )?;
        let removed = if meta.is_dir() {
            std::fs::remove_dir_all(&from)
        } else {
            std::fs::remove_file(&from)
        };
        removed.map_err(|e| {
            let msg = format!("{}: copied, but the source stayed: {e}", args.from);
            JtError::io("PARTIAL", msg, "remove the source file yourself")
        })?;
    }
    Ok(vec![format!("moved {} to {}", args.from, args.to)].into())
}
