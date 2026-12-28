use crate::common::{jt, tmp};

#[test]
fn preview_then_write_is_idempotent() {
    let d = tmp(&[("AGENTS.md", b"# Mine\n")]);
    assert!(jt(d.path(), &["init"]).1.contains("--write"));
    assert_eq!(std::fs::read(d.path().join("AGENTS.md")).unwrap(), b"# Mine\n");
    jt(d.path(), &["init", "--write"]);
    let first = std::fs::read_to_string(d.path().join("AGENTS.md")).unwrap();
    assert!(first.starts_with("# Mine\n") && first.contains("<!-- jitu:start -->"));
    jt(d.path(), &["init", "--write"]);
    assert_eq!(std::fs::read_to_string(d.path().join("AGENTS.md")).unwrap(), first);
}

#[test]
fn all_agents() {
    let d = tmp(&[]);
    assert_eq!(jt(d.path(), &["init", "--agent", "all", "--write"]).0, 0);
    for f in ["AGENTS.md", "CLAUDE.md", "GEMINI.md"] {
        assert!(d.path().join(f).is_file(), "{f}");
    }
}
