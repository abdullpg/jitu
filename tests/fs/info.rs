use crate::common::{jt, tmp};

#[test]
fn says_what_kind_of_file() {
    let d = tmp(&[
        ("a.txt", b"x\ny\n"),
        ("w.txt", b"\xef\xbb\xbfx\r\ny\r\n"),
        ("u.txt", b"\xff\xfeh\0i\0"),
        ("b.bin", b"\0\x01\x02"),
        ("l.txt", b"caf\xe9\n"),
    ]);
    let out = jt(d.path(), &["info", "a.txt", "w.txt", "u.txt", "b.bin", "l.txt"]).1;
    assert_eq!(
        out,
        "a.txt: text utf-8 lf, 2 lines, 4 bytes\n\
         w.txt: text utf-8-bom crlf, 2 lines, 9 bytes\n\
         u.txt: text utf-16le, 6 bytes\n\
         b.bin: binary, 3 bytes\n\
         l.txt: text not-utf-8 lf, 1 lines, 5 bytes\n"
    );
}

#[test]
fn size_lists_biggest_first() {
    let d = tmp(&[("small", b"1"), ("big/a", &[0u8; 50]), ("big/b", &[0u8; 50])]);
    assert_eq!(jt(d.path(), &["size"]).1, "101 total\n100 big/\n1 small\n");
}
