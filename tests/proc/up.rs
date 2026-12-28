use crate::common::{jt, tmp};

#[test]
fn never_upgrades_without_names_or_write() {
    let d = tmp(&[]);
    assert_eq!(jt(d.path(), &["up", "--write"]).0, 2);
    for bad in ["--all", "a b", "x;y"] {
        assert_eq!(jt(d.path(), &["up", "--", bad]).0, 2, "{bad}");
    }
}
