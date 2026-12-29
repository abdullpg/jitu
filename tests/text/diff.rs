use crate::common::{jt, tmp};

#[test]
fn shows_a_unified_diff_and_exits_zero_when_different() {
    let d = tmp(&[("old.txt", b"a\nb\nc\nd\n"), ("new.txt", b"a\nB\nc\nd\n")]);
    let (code, out, _) = jt(d.path(), &["diff", "old.txt", "new.txt"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("--- old.txt") && out.contains("+++ new.txt"), "{out}");
    assert!(out.contains("-b") && out.contains("+B"), "{out}");
    assert!(out.contains("@@ -1,4 +1,4 @@") && out.contains(" d"), "{out}");
    let (_, one, _) = jt(d.path(), &["diff", "-C", "1", "old.txt", "new.txt"]);
    assert!(one.contains("@@ -1,3 +1,3 @@") && !one.contains(" d"), "{one}");
}

#[test]
fn equal_files_exit_one_with_no_output() {
    let d = tmp(&[("a", b"same\n"), ("b", b"same\n"), ("bin", b"\xff\x00")]);
    let (code, out, _) = jt(d.path(), &["diff", "a", "b"]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(jt(d.path(), &["diff", "a", "nope"]).0, 3);
    assert_eq!(jt(d.path(), &["diff", "a", "bin"]).0, 4);
    assert_eq!(jt(d.path(), &["diff", "a"]).0, 2);
}

#[test]
fn handles_utf16_and_bom() {
    let d = tmp(&[("u", b"\xff\xfea\0\n\0b\0\n\0"), ("bom", b"\xef\xbb\xbfa\nb\n")]);
    assert_eq!(jt(d.path(), &["diff", "u", "bom"]).0, 1, "same text in two encodings");
}
