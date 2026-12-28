use crate::common::{jt, tmp};

fn get(d: &tempfile::TempDir, file: &str) -> Vec<u8> {
    std::fs::read(d.path().join(file)).unwrap()
}

#[test]
fn preview_does_not_write() {
    let d = tmp(&[("a", b"old\n")]);
    let (c, o, _) = jt(d.path(), &["sub", "old", "new", "a"]);
    assert!(c == 0 && o.contains("-old") && o.contains("+new") && o.contains("--write"), "{o}");
    assert_eq!(get(&d, "a"), b"old\n");
}

#[test]
fn keeps_crlf_bom_and_dollar() {
    let d = tmp(&[("a", b"\xef\xbb\xbfx\r\ny\r\n"), ("o", b"x\ny\n"), ("n", b"$1\nz\n")]);
    jt(d.path(), &["sub", "--old-file", "o", "--new-file", "n", "a", "--write"]);
    assert_eq!(get(&d, "a"), b"\xef\xbb\xbf$1\r\nz\r\n");
}

#[test]
fn expect_mismatch_writes_nothing() {
    let d = tmp(&[("s/a", b"k\n"), ("s/b", b"k\n")]);
    assert_eq!(jt(d.path(), &["sub", "k", "v", "s", "--expect", "1", "--write"]).0, 4);
    assert_eq!(get(&d, "s/a"), b"k\n");
    assert_eq!(
        jt(d.path(), &["sub", "k", "v", "s", "--expect", "2", "--write"]).1,
        "2 replaced in 2 files.\n"
    );
    assert_eq!(get(&d, "s/b"), b"v\n");
}

#[test]
fn refusals() {
    let d = tmp(&[("a", b"k\n"), ("b", b"\xffk")]);
    assert_eq!(jt(d.path(), &["sub", "", "v", "a", "--write"]).0, 2);
    assert_eq!(jt(d.path(), &["sub", "k", "v", "b", "--write"]).0, 4);
    assert_eq!(jt(d.path(), &["sub", "zz", "v", "a"]).0, 1);
    let mut p = std::fs::metadata(d.path().join("a")).unwrap().permissions();
    p.set_readonly(true);
    std::fs::set_permissions(d.path().join("a"), p).unwrap();
    assert_eq!(jt(d.path(), &["sub", "k", "v", "a", "--write"]).0, 3);
    assert_eq!(get(&d, "a"), b"k\n");
}

#[cfg(unix)]
#[test]
fn symlink_and_mode_survive() {
    use std::os::unix::fs::PermissionsExt;
    let d = tmp(&[("t", b"k\n")]);
    std::fs::set_permissions(d.path().join("t"), std::fs::Permissions::from_mode(0o755)).unwrap();
    std::os::unix::fs::symlink("t", d.path().join("l")).unwrap();
    jt(d.path(), &["sub", "k", "v", "l", "--write"]);
    assert!(d.path().join("l").is_symlink());
    assert_eq!(get(&d, "t"), b"v\n");
    let mode = std::fs::metadata(d.path().join("t")).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o755);
}

#[test]
fn bom_in_text_files_is_dropped() {
    let d =
        tmp(&[("a", b"hello\nworld\n"), ("o", b"\xef\xbb\xbfworld"), ("n", b"\xef\xbb\xbfthere")]);
    jt(d.path(), &["sub", "--old-file", "o", "--new-file", "n", "a", "--write"]);
    assert_eq!(get(&d, "a"), b"hello\nthere\n");
}

#[test]
fn unknown_capture_group_is_refused() {
    let d = tmp(&[("a", b"v = 1\n")]);
    let args = ["sub", r"v = (\d)", "cost $HOME", "a", "--regex", "--write"];
    assert_eq!(jt(d.path(), &args).0, 2);
    assert_eq!(get(&d, "a"), b"v = 1\n");
}

#[test]
fn mixed_line_endings_are_preserved() {
    let d = tmp(&[("a", b"a\r\nb\r\nc\nd\n")]);
    jt(d.path(), &["sub", "c\nd", "c1\nc2\nd", "a", "--write"]);
    assert_eq!(get(&d, "a"), b"a\r\nb\r\nc1\nc2\nd\n");
}

#[test]
fn regex_newline_matches_crlf_file() {
    let d = tmp(&[("a", b"a\r\nb\r\n")]);
    jt(d.path(), &["sub", r"a\nb", "z", "a", "--regex", "--write"]);
    assert_eq!(get(&d, "a"), b"z\r\n");
}

#[test]
fn single_text_file_drops_its_trailing_newline() {
    let d = tmp(&[("a", b"x=1\ny\n"), ("n", b"x=9\n")]);
    jt(d.path(), &["sub", "x=1", "--new-file", "n", "a", "--write"]);
    assert_eq!(get(&d, "a"), b"x=9\ny\n");
}

#[test]
fn huge_preview_finishes() {
    let old: String = (0..200_000).map(|i| format!("k{i}\n")).collect();
    let d = tmp(&[("a", old.as_bytes())]);
    let start = std::time::Instant::now();
    assert_eq!(jt(d.path(), &["sub", "k", "z", "a"]).0, 0);
    assert!(start.elapsed().as_secs() < 30);
}
