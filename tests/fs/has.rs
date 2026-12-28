use crate::common::{jt, tmp};

#[test]
fn finds_files_and_programs() {
    let dir = tmp(&[("keys/publisher.key", b"SECRET")]);
    let (code, out, _) = jt(dir.path(), &["has", "./keys/publisher.key", "cargo"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("ok ./keys/publisher.key"), "{out}");
    assert!(out.contains("ok cargo "), "{out}");
    assert!(!out.contains("SECRET"), "{out}");
}

#[test]
fn any_missing_name_exits_1() {
    let dir = tmp(&[("notes.txt", b"x")]);
    // A bare name is a program, even when a file of that name is in the folder.
    let (code, out, _) = jt(dir.path(), &["has", "notes.txt", "./nope", "cargo"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("missing notes.txt"), "{out}");
    assert!(out.contains("missing ./nope"), "{out}");
    assert!(out.contains("ok cargo "), "{out}");
}

#[test]
fn tilde_is_the_home_folder() {
    let dir = tmp(&[]);
    let (code, out, _) = jt(dir.path(), &["has", "~"]);
    assert_eq!(code, 0, "{out}");
}
