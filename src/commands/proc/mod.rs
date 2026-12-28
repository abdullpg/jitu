//! Commands that work on processes and packages.
pub mod kill;
pub mod ps;
pub mod sys;
pub mod up;

use std::process::{Child, Command, Stdio};

/// Start the child in its own group, so the whole tree can be stopped.
pub fn own_group(command: &mut Command) {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    #[cfg(not(unix))]
    let _ = command;
}

/// Stop a child started with `own_group` and everything it started.
pub fn kill_tree(child: &mut Child) {
    let id = child.id().to_string();
    let mut command = if cfg!(windows) {
        // shortcut: misses grandchildren whose parent already exited; a Job
        // Object would catch them.
        let mut c = Command::new("taskkill");
        c.args(["/T", "/F", "/PID", &id]);
        c
    } else {
        let mut c = Command::new("kill");
        c.args(["-KILL", "--", &format!("-{id}")]);
        c
    };
    let _ = command.stdout(Stdio::null()).stderr(Stdio::null()).status();
    let _ = child.kill();
}
