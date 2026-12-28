//! Say what kind of file something is.
use super::io;
use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {
    #[arg(required = true)]
    files: Vec<String>,
}

fn describe(data: &[u8]) -> String {
    let size = format!("{} bytes", data.len());
    if data.starts_with(&[0xff, 0xfe]) {
        return format!("text utf-16le, {size}");
    }
    if data.starts_with(&[0xfe, 0xff]) {
        return format!("text utf-16be, {size}");
    }
    if data.contains(&0) {
        return format!("binary, {size}");
    }
    let encoding = match std::str::from_utf8(data) {
        Ok(_) if data.starts_with(&[0xef, 0xbb, 0xbf]) => "utf-8-bom",
        Ok(_) => "utf-8",
        Err(_) => "not-utf-8",
    };
    let lf = data.iter().filter(|&&b| b == b'\n').count();
    let crlf = data.windows(2).filter(|w| w == b"\r\n").count();
    let ending = match (lf, crlf) {
        (0, _) => "no-newline",
        (_, 0) => "lf",
        (a, b) if a == b => "crlf",
        _ => "mixed",
    };
    let lines = data.split_inclusive(|&b| b == b'\n').count();
    format!("text {encoding} {ending}, {lines} lines, {size}")
}

pub fn run(args: Args, g: &Global) -> Result<Found, JtError> {
    let mut lines = Vec::new();
    for name in &args.files {
        let data = std::fs::read(g.root.join(name)).map_err(|e| io("READ", name, e))?;
        lines.push(format!("{name}: {}", describe(&data)));
    }
    Ok(lines.into())
}
