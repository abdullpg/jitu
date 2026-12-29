use crate::common::{jt, tmp};

#[test]
fn renames_and_moves_into_a_directory() {
    let d = tmp(&[("a.txt", b"a"), ("dir/b.txt", b"b")]);
    let (code, out, _) = jt(d.path(), &["mv", "a.txt", "c.txt"]);
    assert_eq!((code, out.as_str()), (0, "moved a.txt to c.txt\n"));
    assert!(!d.path().join("a.txt").exists());
    assert_eq!(std::fs::read(d.path().join("c.txt")).unwrap(), b"a");
    assert_eq!(jt(d.path(), &["mv", "c.txt", "dir"]).0, 0);
    assert!(d.path().join("dir/c.txt").is_file());
    assert_eq!(jt(d.path(), &["mv", "dir", "dir2"]).0, 0);
    assert!(d.path().join("dir2/b.txt").is_file() && d.path().join("dir2/c.txt").is_file());
    assert!(!d.path().join("dir").exists());
}

#[test]
fn never_overwrites_without_force() {
    let d = tmp(&[("a.txt", b"new"), ("b.txt", b"old")]);
    let (code, out, _) = jt(d.path(), &["mv", "a.txt", "b.txt"]);
    assert_eq!(code, 4, "{out}");
    assert!(d.path().join("a.txt").exists());
    assert_eq!(std::fs::read(d.path().join("b.txt")).unwrap(), b"old");
    assert_eq!(jt(d.path(), &["mv", "-f", "a.txt", "b.txt"]).0, 0);
    assert!(!d.path().join("a.txt").exists());
    assert_eq!(std::fs::read(d.path().join("b.txt")).unwrap(), b"new");
}

#[test]
fn refuses_bad_targets_and_keeps_everything() {
    let d = tmp(&[("a.txt", b"1"), (".git/config", b"x"), ("sub/x", b"2")]);
    assert_eq!(jt(d.path(), &["mv", "nope", "x"]).0, 3);
    assert_eq!(jt(d.path(), &["mv", "a.txt", "missing/"]).0, 3, "trailing slash needs a directory");
    assert_eq!(jt(d.path(), &["mv", "sub", "sub/inner"]).0, 4, "inside itself");
    assert_eq!(jt(d.path(), &["mv", "a.txt", "a.txt"]).0, 4, "same file");
    assert_eq!(jt(d.path(), &["mv", ".git/config", "x"]).0, 4, "protected");
    assert!(d.path().join(".git/config").exists());
    assert_eq!(jt(d.path(), &["mv", "a.txt", ""]).0, 2);
}
