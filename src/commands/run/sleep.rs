//! Wait, the same way in every shell.
use std::time::Duration;

use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {
    /// Seconds, up to 3600; decimals allowed
    seconds: f64,
}

pub fn run(args: Args, _: &Global) -> Result<Found, JtError> {
    if !(0.0..=3600.0).contains(&args.seconds) {
        return Err(JtError::usage("seconds must be between 0 and 3600", "jt sleep 5"));
    }
    std::thread::sleep(Duration::from_secs_f64(args.seconds));
    Ok(Found { lines: Vec::new(), exit: 0 })
}
