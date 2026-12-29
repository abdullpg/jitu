use std::path::Path;
use std::process::Command;

use crate::common::{jt, tmp};

#[test]
fn never_upgrades_without_names_or_write() {
    let d = tmp(&[]);
    assert_eq!(jt(d.path(), &["up", "--write"]).0, 2);
    for bad in ["--all", "a b", "x;y"] {
        assert_eq!(jt(d.path(), &["up", "--", bad]).0, 2, "{bad}");
    }
}

fn fake_winget(dir: &Path) -> std::path::PathBuf {
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    #[cfg(windows)]
    std::fs::write(bin.join("winget.cmd"), b"@echo off\r\necho winget %*\r\nexit /b 0\r\n")
        .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = bin.join("winget");
        std::fs::write(&path, b"#!/bin/sh\necho winget \"$@\"\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    bin
}

#[test]
fn lists_and_upgrades_through_the_package_manager() {
    let d = tmp(&[]);
    let bin = fake_winget(d.path());
    let old = std::env::var_os("PATH").unwrap_or_default();
    let path =
        std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&old))).unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_jt"))
            .args(args)
            .current_dir(d.path())
            .env("PATH", &path)
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let (code, out, err) = run(&["up"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("winget upgrade --accept-source-agreements"), "{out}");
    let (code, out, _) = run(&["up", "pkg-one"]);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains("would run: winget upgrade --exact")
            && out.contains("--id pkg-one")
            && out.contains("--write"),
        "{out}"
    );
    let (code, out, err) = run(&["up", "--write", "pkg-one"]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(
        out.contains("winget upgrade --exact")
            && out.contains("--accept-package-agreements")
            && out.contains("--disable-interactivity --id pkg-one"),
        "{out}"
    );
}
