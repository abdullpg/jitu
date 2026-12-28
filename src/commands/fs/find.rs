use crate::base::error::JtError;
use crate::base::filter::Filter;
use crate::base::output::{Found, Global};
use crate::base::walk::{walk, Options};

#[derive(clap::Args)]
pub struct Args {
    /// Name glob, or path glob if it contains `/`
    glob: String,
    #[arg(default_value = ".")]
    dir: String,
    /// f = file, d = directory
    #[arg(long = "type", value_parser = ["f", "d"])]
    kind: Option<String>,
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let filter = Filter::new(&args.glob)?;
    let opt = Options { hidden: true, ..Options::default() };
    let lines: Vec<String> = walk(g, &args.dir, opt)?
        .into_iter()
        .filter(|e| args.kind.as_deref().is_none_or(|k| (k == "d") == e.is_dir))
        .filter(|e| filter.matches(&e.rel, &args.dir))
        .map(|e| if e.is_dir { format!("{}/", e.rel) } else { e.rel })
        .collect();
    Ok(lines.into())
}
