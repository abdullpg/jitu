use crate::common::{jt, tmp};

#[test]
fn counts_lines_and_bytes_with_total() {
    let d = tmp(&[("a.txt", b"x\ny\n"), ("s/b.txt", b"no newline")]);
    assert_eq!(jt(d.path(), &["wc", "a.txt"]).1, "2 4 a.txt\n");
    let (code, out, _) = jt(d.path(), &["wc", "a.txt", "s"]);
    assert_eq!((code, out.as_str()), (0, "2 4 a.txt\n1 10 s/b.txt\n3 14 total\n"));
    assert_eq!(jt(d.path(), &["wc", "nope"]).0, 3);
}
