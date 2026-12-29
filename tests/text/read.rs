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

#[test]
fn streamed_ranges_and_tail_match_the_full_read() {
    let body: String = (1..=20).map(|i| format!("line {i}\n")).collect();
    let d = tmp(&[("a", body.as_bytes())]);
    assert_eq!(jt(d.path(), &["read", "a:2-3"]).1, "2: line 2\n3: line 3\n");
    assert_eq!(jt(d.path(), &["read", "a:21"]).0, 1);
    // tail counts from the end of the whole file, then the range is applied.
    assert_eq!(jt(d.path(), &["read", "a:1-3", "--tail", "2"]).0, 1);
    assert_eq!(jt(d.path(), &["read", "a:19-20", "--tail", "2"]).1, "19: line 19\n20: line 20\n");
    assert_eq!(jt(d.path(), &["read", "a:1-3", "--tail", "19"]).1, "2: line 2\n3: line 3\n");
    assert_eq!(jt(d.path(), &["read", "a", "--tail", "0"]).1, "");
}

#[test]
fn bom_empty_file_and_missing_newline() {
    let d = tmp(&[("bom", b"\xef\xbb\xbfone\r\ntwo"), ("empty", b"")]);
    assert_eq!(jt(d.path(), &["read", "bom"]).1, "1: one\n2: two\n");
    assert_eq!(jt(d.path(), &["read", "bom:2-2"]).1, "2: two\n");
    assert_eq!(jt(d.path(), &["read", "empty"]).0, 0);
    assert_eq!(jt(d.path(), &["read", "empty:1"]).0, 1);
}

#[test]
fn range_across_the_first_read_chunk() {
    let body: String = (1..=3000).map(|i| format!("{i} {}\n", "x".repeat(100))).collect();
    let d = tmp(&[("big", body.as_bytes())]);
    let out = jt(d.path(), &["read", "big:100-101"]).1;
    assert!(out.starts_with("100: 100 xxxx") && out.contains("\n101: 101 xxxx"), "{out}");
    assert_eq!(out.lines().count(), 2);
    let tail = jt(d.path(), &["read", "big:2998-3000", "--tail", "2"]).1;
    assert!(tail.starts_with("2999: ") && tail.contains("\n3000: "), "{tail}");
}
