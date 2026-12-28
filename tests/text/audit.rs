//! Regressions from the bug audit.
use std::process::Command;

use crate::common::{jt, tmp};

#[test]
fn grep_and_read_utf16_and_report_unreadable_text() {
    let d = tmp(&[("u.txt", b"\xff\xfeh\0i\0\r\0\n\0"), ("l.txt", b"hi caf\xe9\n")]);
    assert_eq!(jt(d.path(), &["grep", "hi", "u.txt"]).1, "u.txt:1: hi\n");
    assert_eq!(jt(d.path(), &["read", "u.txt"]).1, "1: hi\n");
    assert_eq!(jt(d.path(), &["grep", "hi", "l.txt"]).0, 4);
    let out = jt(d.path(), &["grep", "hi"]).1;
    assert!(out.contains("1 files skipped (not UTF-8)"), "{out}");
}

#[test]
fn newline_in_a_grep_pattern_is_an_error() {
    let d = tmp(&[("a", b"x\ny\n")]);
    assert_eq!(jt(d.path(), &["grep", "x\ny"]).0, 2);
}

#[test]
fn caret_adds_no_extra_line() {
    let d = tmp(&[("a", b"a\nb\n")]);
    assert_eq!(jt(d.path(), &["sub", "^", "# ", "a", "--regex", "--write"]).0, 0);
    assert_eq!(std::fs::read(d.path().join("a")).unwrap(), b"# a\n# b\n");
}

#[test]
fn globs_with_brackets_and_paths_under_the_searched_folder() {
    let d = tmp(&[("app/[id]/page.tsx", b"needle")]);
    assert_eq!(jt(d.path(), &["find", "app/[id]/*"]).1, "app/[id]/page.tsx\n");
    assert_eq!(jt(d.path(), &["grep", "needle", "--glob", "app/[id]/*"]).0, 0);
    assert_eq!(jt(d.path(), &["find", "[id]/*", "app"]).1, "app/[id]/page.tsx\n");
    assert_eq!(jt(d.path(), &["find", "./app/*/*.tsx"]).0, 0);
}

#[test]
fn init_keeps_prose_and_line_endings() {
    let prose = "Markers look like <!-- jitu:start --> here.\r\n\r\nImportant rules\r\n\r\n\
                 <!-- jitu:start -->\r\nold\r\n<!-- jitu:end -->\r\n";
    let d = tmp(&[("AGENTS.md", prose.as_bytes())]);
    assert_eq!(jt(d.path(), &["init", "--write"]).0, 0);
    let got = std::fs::read_to_string(d.path().join("AGENTS.md")).unwrap();
    assert!(got.contains("Important rules") && !got.contains("old\r\n"), "{got}");
    assert_eq!(got.matches('\n').count(), got.matches("\r\n").count(), "mixed endings");
    assert!(jt(d.path(), &["init"]).1.contains("up to date"));
}

#[cfg(unix)]
#[test]
fn init_refuses_a_linked_guide() {
    let d = tmp(&[("secret", b"key")]);
    std::os::unix::fs::symlink(d.path().join("secret"), d.path().join("AGENTS.md")).unwrap();
    assert_eq!(jt(d.path(), &["init", "--write"]).0, 4);
}

#[test]
fn git_bash_path_rewriting_is_refused() {
    let d = tmp(&[("m", b"url=X\n")]);
    let run = |extra: &str| {
        Command::new(env!("CARGO_BIN_EXE_jt"))
            .args(["sub", "X", "C:/Git/api", "m"])
            .env("MSYSTEM", "MINGW64")
            .env("EXEPATH", "C:\\Git\\bin")
            .env("MSYS_NO_PATHCONV", extra)
            .env_remove(if extra.is_empty() { "MSYS_NO_PATHCONV" } else { "-" })
            .current_dir(d.path())
            .output()
            .unwrap()
            .status
            .code()
    };
    assert_eq!(run(""), Some(2));
    assert_eq!(run("1"), Some(0));
}

#[test]
fn text_starting_with_a_dash_needs_no_double_dash() {
    let d = tmp(&[("t", b"\"-limusic,-plugins,-lrcred\"\n")]);
    let (old, new) = ("-plugins,-lrcred", "-plugins,-lrcmux,-lrcred");
    let (code, out, err) = jt(d.path(), &["sub", old, new, "t", "--write", "--expect", "1"]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(jt(d.path(), &["grep", "-plugins,-lrcmux", "t", "--files"]).1, "t\n");
    // A mistyped option must still stop the run, not become text.
    assert_ne!(jt(d.path(), &["sub", "a", "b", "t", "--wrte"]).0, 0);
}
