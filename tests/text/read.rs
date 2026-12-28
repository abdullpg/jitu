use crate::common::{jt, tmp};

#[test]
fn ranges() {
    let d = tmp(&[("a", b"one\r\ntwo\r\nthree\r\n")]);
    assert_eq!(jt(d.path(), &["read", "a:2-3"]).1, "2: two\n3: three\n");
    assert_eq!(jt(d.path(), &["read", "a:3"]).1, "3: three\n");
    assert_eq!(jt(d.path(), &["read", "a:9"]).0, 1);
    assert_eq!(jt(d.path(), &["read", "a:3-1"]).0, 2);
}

#[test]
fn absolute_path_and_binary() {
    let d = tmp(&[("a", b"one\n"), ("b", b"\xff")]);
    let p = d.path().join("a");
    assert_eq!(jt(d.path(), &["read", p.to_str().unwrap()]).1, "1: one\n");
    assert_eq!(jt(d.path(), &["read", "b"]).0, 4);
}

#[test]
fn several_files_and_tail() {
    let d = tmp(&[("a", b"1\n2\n3\n"), ("b", b"x\n")]);
    assert_eq!(jt(d.path(), &["read", "a:1", "b"]).1, "== a\n1: 1\n== b\n1: x\n");
    assert_eq!(jt(d.path(), &["read", "a", "--tail", "2"]).1, "2: 2\n3: 3\n");
}
