use std::process::Command;

use crate::common::{jt, tmp};

fn sleeper() -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_jt")).args(["sleep", "60"]).spawn().unwrap()
}

#[test]
fn lists_previews_and_kills() {
    let d = tmp(&[]);
    let mut child = sleeper();
    let pid = child.id().to_string();
    let out = jt(d.path(), &["ps", "jt", "--limit", "1000"]).1;
    assert!(out.lines().any(|l| l.starts_with(&format!("{pid} "))), "{out}");
    let (code, out, _) = jt(d.path(), &["kill", &pid]);
    assert!(code == 0 && out.contains("--write"), "{out}");
    assert!(child.try_wait().unwrap().is_none(), "preview must not kill");
    assert_eq!(jt(d.path(), &["kill", &pid, "--write"]).0, 0);
    assert!(!child.wait().unwrap().success());
}

#[test]
fn refuses_system_pids() {
    let d = tmp(&[]);
    for pid in ["0", "1", "4"] {
        assert_eq!(jt(d.path(), &["kill", pid]).0, 4, "{pid}");
    }
    assert_eq!(jt(d.path(), &["kill", "999999999"]).0, 3);
}
