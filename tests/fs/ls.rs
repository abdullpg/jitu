use crate::common::{jt, tmp};

#[test]
fn tree_respects_gitignore() {
    let d = tmp(&[(".gitignore", b"x.log\n"), ("x.log", b""), ("src/a b.rs", b"")]);
    let (c, o, _) = jt(d.path(), &["ls"]);
    assert_eq!((c, o.as_str()), (0, "src/\n  a b.rs\n"));
}

#[test]
fn limit_and_offset() {
    let d = tmp(&[("a", b""), ("b", b""), ("c", b"")]);
    assert_eq!(jt(d.path(), &["ls", "--limit", "2"]).1, "a\nb\n... 1 more: --offset 2\n");
    let (c, o, _) = jt(d.path(), &["ls", "--offset", "9"]);
    assert_eq!((c, o.as_str()), (0, ""));
}

#[test]
fn json_and_root() {
    let d = tmp(&[("s/a", b"")]);
    assert_eq!(
        jt(d.path(), &["ls", "--root", "s", "--json"]).1.trim(),
        r#"{"lines":["a"],"next_offset":null,"total":1}"#
    );
}

#[test]
fn missing_dir_and_bad_flag() {
    let d = tmp(&[]);
    let (c, _, e) = jt(d.path(), &["ls", "nope"]);
    assert!(c == 3 && e.starts_with("error[NOT_FOUND]:") && e.contains("\nfix: "), "{e}");
    let (c, _, e) = jt(d.path(), &["ls", "--bogus"]);
    assert!(c == 2 && e.starts_with("error[USAGE]:"), "{e}");
}

#[test]
fn parent_gitignore_outside_a_repo_is_ignored() {
    let d = tmp(&[(".gitignore", b"*\n"), ("proj/a", b"")]);
    assert_eq!(jt(&d.path().join("proj"), &["ls"]).1, "a\n");
}

#[test]
fn empty_path_is_refused() {
    let d = tmp(&[("a", b"k\n")]);
    assert_eq!(jt(d.path(), &["sub", "k", "v", "", "--write"]).0, 2);
}
