//! Arguments and dispatch.
use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::{Parser, Subcommand};

use crate::base::error::JtError;
use crate::base::output::{emit, printable, Found, Global};
use crate::commands::fs::{cp, find, has, info, ls, mkdir, mv, rm, size};
use crate::commands::meta::{help, hook, init, mcp};
use crate::commands::proc::{kill, ps, sys, up};
use crate::commands::run::{self, sleep};
use crate::commands::text::{diff, edit, grep, read, sub, wc};

#[derive(Parser)]
#[command(
    name = "jt",
    version,
    about = "jt (jitu): a compact file and build tool for AI coding agents",
    after_help = "Guide for agents: jt help --ai",
    disable_help_subcommand = true,
    arg_required_else_help = true
)]
struct Cli {
    #[command(flatten)]
    global: Global,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Compact directory tree
    Ls(ls::Args),
    /// Find files by glob
    Find(find::Args),
    /// Check that files and programs exist
    Has(has::Args),
    /// Search file contents
    Grep(grep::Args),
    /// Read files with line numbers
    Read(read::Args),
    /// Unified diff between two files (exit 1 when they are equal)
    Diff(diff::Args),
    /// Several exact replacements in one file (previews first)
    Edit(edit::Args),
    /// Count lines and bytes
    Wc(wc::Args),
    /// Replace text (previews first)
    Sub(sub::Args),
    /// Copy files or directories
    Cp(cp::Args),
    /// Move or rename files and directories
    Mv(mv::Args),
    /// Make directories
    Mkdir(mkdir::Args),
    /// Remove files or directories (previews first)
    Rm(rm::Args),
    /// What kind of file is this
    Info(info::Args),
    /// What takes the space
    Size(size::Args),
    /// List processes
    Ps(ps::Args),
    /// Machine summary: OS, CPUs, RAM, GPU
    Sys(sys::Args),
    /// Stop processes (previews first)
    Kill(kill::Args),
    /// Outdated packages; upgrade named ones
    Up(up::Args),
    /// Usage summary
    Help(help::Args),
    /// Wait some seconds
    Sleep(sleep::Args),
    /// Claude Code hook: reject long chains and script heredocs
    Hook(hook::Args),
    /// Add the jt guide to agent instruction files
    Init(init::Args),
    /// MCP server on stdin/stdout for other agents
    Mcp(mcp::Args),
    /// Run a program and show only what matters
    Run(run::Args),
}

fn dispatch(command: Command, g: &Global) -> Result<Found, JtError> {
    match command {
        Command::Ls(args) => ls::run(args, g),
        Command::Find(args) => find::run(args, g),
        Command::Has(args) => has::run(args, g),
        Command::Grep(args) => grep::run(args, g),
        Command::Read(args) => read::run(args, g),
        Command::Diff(args) => diff::run(args, g),
        Command::Edit(args) => edit::run(args, g),
        Command::Wc(args) => wc::run(args, g),
        Command::Sleep(args) => sleep::run(args, g),
        Command::Sub(args) => sub::run(args, g),
        Command::Cp(args) => cp::run(args, g),
        Command::Mv(args) => mv::run(args, g),
        Command::Mkdir(args) => mkdir::run(args, g),
        Command::Rm(args) => rm::run(args, g),
        Command::Info(args) => info::run(args, g),
        Command::Size(args) => size::run(args, g),
        Command::Ps(args) => ps::run(args, g),
        Command::Sys(args) => sys::run(args, g),
        Command::Kill(args) => kill::run(args, g),
        Command::Up(args) => up::run(args, g),
        Command::Help(args) => help::run(args, g),
        Command::Hook(args) => hook::run(args, g),
        Command::Init(args) => init::run(args, g),
        Command::Mcp(args) => mcp::run(args, g),
        Command::Run(args) => run::run(args, g),
    }
}

pub fn run() -> ExitCode {
    let result = match Cli::try_parse() {
        Ok(cli) => dispatch(cli.command, &cli.global).map(|out| (out, cli.global)),
        Err(e)
            if matches!(
                e.kind(),
                ErrorKind::DisplayHelp
                    | ErrorKind::DisplayVersion
                    | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
            ) =>
        {
            let _ = e.print();
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            let text = e.to_string();
            let head: Vec<&str> =
                text.lines().take_while(|l| !l.trim().is_empty()).map(str::trim).collect();
            let first = head.join(" ");
            let msg = first.strip_prefix("error: ").unwrap_or(&first);
            Err(JtError::usage(msg, "jt <command> --help"))
        }
    };
    match result {
        Ok((out, g)) => {
            emit(&out.lines, &g);
            ExitCode::from(out.exit)
        }
        Err(e) => {
            eprintln!("error[{}]: {}\nfix: {}", e.code, printable(&e.msg), e.fix);
            ExitCode::from(e.exit)
        }
    }
}
