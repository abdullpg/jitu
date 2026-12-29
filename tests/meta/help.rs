use crate::common::{jt, tmp};

#[test]
fn ai_help_is_short_and_complete() {
    let d = tmp(&[]);
    let (c, o, _) = jt(d.path(), &["help", "--ai"]);
    assert!(c == 0 && o.lines().count() < 60);
    for w in
        ["ls", "find", "grep", "read", "diff", "mv", "mcp", "sub", "--write", "--offset", "Exit"]
    {
        assert!(o.contains(w), "{w}");
    }
}

#[test]
fn no_arguments_explains_what_jt_is() {
    let (c, o, e) = jt(tmp(&[]).path(), &[]);
    let text = o + &e;
    assert!(c == 0 && text.contains("jitu") && text.contains("AI coding agents"), "{text}");
}
