use crate::common::{jt, tmp};

#[test]
fn copies_without_overwriting() {
    let d = tmp(&[("a.txt", b"new"), ("b.txt", b"old"), ("s/n/f.txt", b"f")]);
    assert_eq!(jt(d.path(), &["cp", "a.txt", "b.txt"]).0, 4);
    assert_eq!(std::fs::read(d.path().join("b.txt")).unwrap(), b"old");
    assert_eq!(jt(d.path(), &["cp", "a.txt", "b.txt", "--force"]).0, 0);
    assert_eq!(std::fs::read(d.path().join("b.txt")).unwrap(), b"new");
    assert_eq!(jt(d.path(), &["cp", "s", "t"]).0, 4, "needs -r");
    assert_eq!(jt(d.path(), &["cp", "-r", "s", "t"]).0, 0);
    assert!(d.path().join("t/n/f.txt").is_file());
    assert_eq!(jt(d.path(), &["cp", "-r", "s", "s/inner"]).0, 4);
    assert_eq!(jt(d.path(), &["cp", "a.txt", "a.txt", "--force"]).0, 4);
    assert_eq!(std::fs::read(d.path().join("a.txt")).unwrap(), b"new");
}

#[test]
fn mkdir_makes_parents() {
    let d = tmp(&[("f", b"")]);
    assert_eq!(jt(d.path(), &["mkdir", "a/b/c", "x"]).0, 0);
    assert!(d.path().join("a/b/c").is_dir() && d.path().join("x").is_dir());
    assert_eq!(jt(d.path(), &["mkdir", "a/b"]).0, 0, "existing is fine");
    assert_eq!(jt(d.path(), &["mkdir", "f"]).0, 3);
}
