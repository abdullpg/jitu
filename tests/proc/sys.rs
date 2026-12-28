use crate::common::{jt, tmp};

#[test]
fn system_summary_and_cpu_sorted_processes() {
    let d = tmp(&[]);
    let (code, out, _) = jt(d.path(), &["sys"]);
    assert_eq!(code, 0, "{out}");
    for key in ["os: ", "cpus: ", "ram: "] {
        assert!(out.lines().any(|l| l.starts_with(key)), "{key}: {out}");
    }
    let out = jt(d.path(), &["ps", "--sort", "cpu", "--limit", "5"]).1;
    let seconds: Vec<f64> = out
        .lines()
        .filter(|l| !l.starts_with("..."))
        .map(|l| l.split(' ').nth(2).unwrap().trim_end_matches('s').parse().unwrap())
        .collect();
    assert!(!seconds.is_empty() && seconds.windows(2).all(|w| w[0] >= w[1]), "{out}");
}
