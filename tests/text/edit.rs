use crate::common::{jt, tmp};

const BLOCKS: &[u8] =
    b"@@old\n  a: 1\n@@new\n  a: 2\n  b: 3\n@@end\n@@old\n  b: 3\n@@new\n  b: 4\n@@end\n";

#[test]
fn applies_blocks_in_order_and_keeps_crlf_and_bom() {
    let d = tmp(&[("f.txt", b"\xef\xbb\xbfx\r\n  a: 1\r\nend"), ("e", BLOCKS)]);
    let (code, out, _) = jt(d.path(), &["edit", "f.txt", "--from", "e"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("--write") && out.contains("+  b: 4"), "{out}");
    assert_eq!(jt(d.path(), &["edit", "f.txt", "--from", "e", "--write"]).0, 0);
    let got = std::fs::read(d.path().join("f.txt")).unwrap();
    assert_eq!(got, b"\xef\xbb\xbfx\r\n  a: 2\r\n  b: 4\r\nend");
}

#[test]
fn one_bad_block_writes_nothing() {
    let body: &[u8] = b"  a: 1\n  a: 1\nxa: 5\nz\n";
    let d = tmp(&[("f", body)]);
    let cases: &[(&str, i32)] = &[
        ("@@old\nz\n@@new\ny\n@@end\n@@old\n  a: 1\n@@new\nq\n@@end\n", 4), // twice
        ("@@old\nnope\n@@new\ny\n@@end\n", 4),
        ("@@old\na: 5\n@@new\ny\n@@end\n", 4), // only the middle of a line
        ("@@old\nz\n@@new\ny\n", 2),           // not closed
        ("@@old\n@@new\ny\n@@end\n", 2),       // empty old
        ("junk\n", 2),
    ];
    for (blocks, want) in cases {
        std::fs::write(d.path().join("e"), blocks).unwrap();
        let (code, _, err) = jt(d.path(), &["edit", "f", "--from", "e", "--write"]);
        assert_eq!(code, *want, "{blocks}: {err}");
        assert_eq!(std::fs::read(d.path().join("f")).unwrap(), body);
    }
}

#[test]
fn empty_new_deletes_the_lines_and_last_line_matches() {
    let d =
        tmp(&[("f", b"a\nb\nc"), ("e", b"@@old\nb\n@@new\n@@end\n@@old\nc\n@@new\nd\n@@end\n")]);
    assert_eq!(jt(d.path(), &["edit", "f", "--from", "e", "--write"]).0, 0);
    assert_eq!(std::fs::read(d.path().join("f")).unwrap(), b"a\nd");
}
