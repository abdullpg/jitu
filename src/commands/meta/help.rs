use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {
    /// Short guide to paste into CLAUDE.md / AGENTS.md / GEMINI.md
    #[arg(long)]
    ai: bool,
}

const TEXT: &str = include_str!("ai.txt");

pub fn run(_args: Args, _g: &Global) -> Result<Found, JtError> {
    Ok(TEXT.lines().map(str::to_string).collect::<Vec<_>>().into())
}
