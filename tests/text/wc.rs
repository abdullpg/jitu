use crate::common::{jt, tmp};

#[test]
fn counts_lines_and_bytes_with_total() {
    let d = tmp(&[("a.txt", b"x\ny\n"), ("s/b.txt", b"no newline")]);
    assert_eq!(jt(d.path(), &["wc", "a.txt"]).1, "2 4 a.txt\n");
    let (code, out, _) = jt(d.path(), &["wc", "a.txt", "s"]);
    assert_eq!((code, out.as_str()), (0, "2 4 a.txt\n1 10 s/b.txt\n3 14 total\n"));
    assert_eq!(jt(d.path(), &["wc", "nope"]).0, 3);
}

#[test]
fn many_files_keep_order_and_total() {
    let files: Vec<(String, Vec<u8>)> =
        (0..40).map(|i| (format!("f{i:02}.txt"), b"a\nb\n".to_vec())).collect();
    let refs: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
    let d = tmp(&refs);
    let (code, out, _) = jt(d.path(), &["wc", "."]);
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 41, "{out}");
    assert_eq!(lines[0], "2 4 f00.txt");
    assert_eq!(lines[39], "2 4 f39.txt");
    assert_eq!(lines[40], "80 160 total");
}
