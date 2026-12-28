//! Count lines and bytes.
use crate::base::error::JtError;
use crate::base::output::{Found, Global};
use crate::base::walk::{walk, Options};

#[derive(clap::Args)]
pub struct Args {
    /// Files or directories
    #[arg(required = true)]
    paths: Vec<String>,
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let mut out = Vec::new();
    let (mut lines, mut bytes) = (0, 0);
    for path in &args.paths {
        for entry in walk(g, path, Options { hidden: true, ..Options::default() })? {
            if entry.is_dir || (entry.is_link && entry.depth > 0) {
                continue;
            }
            let data = std::fs::read(&entry.path).map_err(|e| {
                JtError::io("READ", format!("{}: {e}", entry.rel), "check the file permissions")
            })?;
            // A last line without a newline still counts, as in `read`.
            let n = data.split_inclusive(|&b| b == b'\n').count();
            lines += n;
            bytes += data.len();
            out.push(format!("{n} {} {}", data.len(), entry.rel));
        }
    }
    if out.len() > 1 {
        out.push(format!("{lines} {bytes} total"));
    }
    Ok(out.into())
}
