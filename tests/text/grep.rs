use crate::common::{jt, tmp};

#[test]
fn literal_by_default_and_context() {
    let d = tmp(&[("a.txt", b"x\nf(a.b)\ny\n"), ("bin", b"\xff\x00f(a.b)")]);
    assert_eq!(jt(d.path(), &["grep", "f(a.b)"]).1, "a.txt:2: f(a.b)\n");
    assert_eq!(
        jt(d.path(), &["grep", "f(a.b)", "-C", "1"]).1,
        "a.txt-1- x\na.txt:2: f(a.b)\na.txt-3- y\n"
    );
}

#[test]
fn dash_pattern_files_and_exit() {
    let d = tmp(&[("a.md", b"-foo\n-foo\n")]);
    assert_eq!(jt(d.path(), &["grep", "--files", "--", "-foo"]).1, "a.md\n");
    assert_eq!(jt(d.path(), &["grep", "zzz"]).0, 1);
    assert_eq!(jt(d.path(), &["grep", "(", "--regex"]).0, 2);
}

#[test]
fn long_line_clipped() {
    let d = tmp(&[("m.js", "é".repeat(500).as_bytes())]);
    let o = jt(d.path(), &["grep", "é"]).1;
    assert!(o.ends_with("…\n") && o.chars().count() < 330);
}

#[test]
fn match_far_into_a_line_is_shown() {
    let line = format!("{}needle{}", "a".repeat(800), "b".repeat(800));
    let d = tmp(&[("m.js", line.as_bytes())]);
    let o = jt(d.path(), &["grep", "needle"]).1;
    assert!(o.contains("needle") && o.chars().count() < 330, "{o}");
}

#[test]
fn several_paths_without_repeats() {
    let d = tmp(&[("a/x.txt", b"hit\n"), ("b.txt", b"hit\n"), ("c.txt", b"hit\n")]);
    let (code, out, _) = jt(d.path(), &["grep", "hit", "b.txt", "a", "a/x.txt"]);
    assert_eq!((code, out.as_str()), (0, "b.txt:1: hit\na/x.txt:1: hit\n"));
    assert_eq!(jt(d.path(), &["grep", "hit", "b.txt", "nope"]).0, 3);
}

#[test]
fn exclude_drops_folders_and_files() {
    let d = tmp(&[("src/a.ts", b"hit"), ("src/locales/b.ts", b"hit"), ("src/c.md", b"hit")]);
    let args = ["grep", "hit", "--exclude", "locales", "--exclude", "*.md"];
    assert_eq!(jt(d.path(), &args).1, "src/a.ts:1: hit\n");
}
