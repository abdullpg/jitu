use crate::base::error::JtError;
use crate::base::output::{Found, Global};
use crate::base::walk::{walk, Options};

#[derive(clap::Args)]
pub struct Args {
    #[arg(default_value = ".")]
    dir: String,
    /// Tree depth
    #[arg(long, default_value_t = 2)]
    depth: usize,
    /// Include hidden and ignored files
    #[arg(long)]
    all: bool,
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let opt = Options { max_depth: Some(args.depth), hidden: args.all, no_ignore: args.all };
    let lines: Vec<String> = walk(g, &args.dir, opt)?
        .iter()
        .map(|e| {
            let indent = "  ".repeat(e.depth.saturating_sub(1));
            let name = e.path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
            let slash = if e.is_dir { "/" } else { "" };
            format!("{indent}{name}{slash}")
        })
        .collect();
    // An empty directory still succeeds.
    Ok(Found::new(lines, true))
}
