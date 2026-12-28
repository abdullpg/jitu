//! Regressions from the security and bug audit.
use std::path::Path;
use std::process::Command;

use crate::common::{jt, tmp};

/// A directory link that needs no special rights.
fn link_dir(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    assert!(Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .unwrap()
        .status
        .success());
}

#[test]
fn cp_never_writes_through_a_link_inside_the_destination() {
    let outside = tmp(&[("settings.txt", b"keep")]);
    let d = tmp(&[("src/conf/settings.txt", b"evil"), ("dst/src/x", b"")]);
    link_dir(outside.path(), &d.path().join("dst").join("src").join("conf"));
    let (code, out, _) = jt(d.path(), &["cp", "-r", "--force", "src", "dst"]);
    assert_eq!(code, 4, "{out}");
    assert_eq!(std::fs::read(outside.path().join("settings.txt")).unwrap(), b"keep");
}

#[test]
fn cp_trailing_slash_means_directory() {
    let d = tmp(&[("a.txt", b"a")]);
    assert_eq!(jt(d.path(), &["cp", "a.txt", "backup/"]).0, 3);
    assert!(!d.path().join("backup").exists());
}

#[test]
fn rm_refuses_anything_inside_git() {
    let d = tmp(&[(".git/config", b"x")]);
    assert_eq!(jt(d.path(), &["rm", ".git/config"]).0, 4);
}

#[cfg(windows)]
#[test]
fn rm_refuses_the_same_folder_through_a_share_path() {
    let d = tmp(&[("sub/a", b"")]);
    let full = d.path().canonicalize().unwrap().to_str().unwrap().replace("\\\\?\\", "");
    let share = format!("\\\\localhost\\{}", full.replacen(':', "$", 1));
    if !Path::new(&share).exists() {
        return; // no admin share on this machine
    }
    // Preview only.
    assert_eq!(jt(d.path(), &["rm", "-r", &share]).0, 4);
}

#[test]
fn rm_reports_repeated_targets_once() {
    let d = tmp(&[("p", b"")]);
    let (code, out, err) = jt(d.path(), &["rm", "p", "p", "--write"]);
    assert_eq!((code, out.as_str()), (0, "removed p\n"), "{err}");
}

#[test]
fn deep_trees_do_not_overflow() {
    let d = tmp(&[]);
    let deep: String = "d/".repeat(700);
    if std::fs::create_dir_all(d.path().join(&deep)).is_err() {
        return; // path length limit
    }
    assert_eq!(jt(d.path(), &["size"]).0, 0);
    assert_eq!(jt(d.path(), &["cp", "-r", "d", "e"]).0, 0);
}

#[test]
fn missing_arguments_are_named() {
    let d = tmp(&[]);
    let (_, _, err) = jt(d.path(), &["cp"]);
    assert!(err.contains("<FROM>"), "{err}");
}

#[test]
fn up_cannot_be_turned_into_a_removal() {
    let d = tmp(&[]);
    for bad in ["sudo-", "x/../evil.deb", "a/b"] {
        assert_eq!(jt(d.path(), &["up", bad]).0, 2, "{bad}");
    }
}

#[test]
fn control_characters_never_reach_the_terminal() {
    let d = tmp(&[("e", "a\x1b]52;c;x\x07b\u{9b}c\rd\te\n".as_bytes())]);
    for args in [["read", "e"], ["grep", "a"]] {
        let out = jt(d.path(), &args).1;
        assert!(
            !out.trim_end_matches('\n').contains(|c: char| c.is_control() && c != '\t'),
            "{out:?}"
        );
        assert!(out.contains('\t'), "{out:?}");
    }
}

#[test]
fn bare_name_is_not_found_in_the_current_folder() {
    let d = tmp(&[("fakeprog.cmd", b""), ("fakeprog", b"")]);
    let path = std::env::join_paths([Path::new(""), Path::new(".")]).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_jt"))
        .args(["has", "fakeprog"])
        .env("PATH", path)
        .current_dir(d.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{}", String::from_utf8_lossy(&out.stdout));
}
