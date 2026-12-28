use crate::common::{jt, tmp};

#[test]
fn by_name_and_type() {
    let d = tmp(&[("src/a.rs", b""), (".github/b.rs", b""), ("c.txt", b"")]);
    assert_eq!(jt(d.path(), &["find", "*.rs"]).1, ".github/b.rs\nsrc/a.rs\n");
    assert_eq!(jt(d.path(), &["find", "src", "--type", "d"]).1, "src/\n");
}

#[test]
fn no_match_is_1_bad_glob_is_2() {
    let d = tmp(&[]);
    assert_eq!(jt(d.path(), &["find", "*.zz"]).0, 1);
    assert_eq!(jt(d.path(), &["find", "["]).0, 2);
}
