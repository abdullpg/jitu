use std::time::{Duration, Instant};

use crate::common::{jt, tmp};

#[test]
fn waits_and_rejects_bad_values() {
    let d = tmp(&[]);
    let start = Instant::now();
    assert_eq!(jt(d.path(), &["sleep", "0.3"]).0, 0);
    assert!(start.elapsed() >= Duration::from_millis(300));
    for bad in ["-1", "nan", "3601", "soon"] {
        assert_eq!(jt(d.path(), &["sleep", "--", bad]).0, 2, "{bad}");
    }
}
