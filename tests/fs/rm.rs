use crate::common::{jt, tmp};

#[test]
fn previews_then_removes() {
    let d = tmp(&[("a.txt", b"1"), ("dir/b.txt", b"2")]);
    let (code, out, _) = jt(d.path(), &["rm", "a.txt"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("--write"), "{out}");
    assert!(d.path().join("a.txt").exists());
    assert_eq!(jt(d.path(), &["rm", "a.txt", "--write"]).0, 0);
    assert!(!d.path().join("a.txt").exists());
    assert_eq!(jt(d.path(), &["rm", "dir", "--write"]).0, 4, "needs -r");
    assert_eq!(jt(d.path(), &["rm", "-r", "dir", "--write"]).0, 0);
    assert!(!d.path().join("dir").exists());
}

#[test]
fn refuses_dangerous_targets_and_removes_nothing() {
    let d = tmp(&[("keep.txt", b"1"), (".git/HEAD", b"x"), ("sub/c.txt", b"3")]);
    let parent = d.path().parent().unwrap().to_str().unwrap().to_string();
    let home = std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap();
    let top = if cfg!(windows) { "C:\\" } else { "/" };
    for bad in [".", "..", "sub/..", ".git", parent.as_str(), home.as_str(), top] {
        // Never with --write: a broken guard must not delete anything real.
        let (code, out, err) = jt(d.path(), &["rm", "-r", "keep.txt", bad]);
        assert_eq!(code, 4, "{bad}: {out}{err}");
    }
    assert_eq!(jt(d.path(), &["rm", "keep.txt", "nope", "--write"]).0, 3);
    assert!(d.path().join("keep.txt").exists(), "one bad target stops all");
}
