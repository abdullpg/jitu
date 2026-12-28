//! Make directories, parents included.
use super::io;
use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {
    #[arg(required = true)]
    paths: Vec<String>,
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    for name in &args.paths {
        std::fs::create_dir_all(g.root.join(name)).map_err(|e| io("MKDIR", name, e))?;
    }
    Ok(Found { lines: Vec::new(), exit: 0 })
}
