use crate::common::{jt, tmp};

const JT: &str = env!("CARGO_BIN_EXE_jt");

#[test]
fn passes_exit_code_and_shows_errors() {
    let d = tmp(&[]);
    let (c, o, _) = jt(d.path(), &["run", "--", JT, "read", "nope"]);
    assert_eq!(c, 3, "{o}");
    assert!(
        o.starts_with("exit 3 | ") && o.contains("error[NOT_FOUND]") && o.contains("log: "),
        "{o}"
    );
}

#[test]
fn keeps_only_errors_and_tail() {
    let body: String = (0..500)
        .map(|i| if i == 100 { "error: boom\n".to_string() } else { format!("line {i}\n") })
        .collect();
    let d = tmp(&[("log", body.as_bytes())]);
    let o = jt(d.path(), &["run", "--tail", "3", "--", JT, "read", "log", "--limit", "1000"]).1;
    assert!(o.contains("error: boom") && o.contains("line 499") && !o.contains("line 300"), "{o}");
    assert!(o.lines().count() < 20, "{o}");
}

#[test]
fn unknown_program() {
    let d = tmp(&[]);
    let (c, _, e) = jt(d.path(), &["run", "--", "no-such-program-xyz"]);
    assert!(c == 3 && e.starts_with("error[SPAWN]:"), "{e}");
}

#[cfg(windows)]
#[test]
fn finds_cmd_scripts_on_path() {
    let d = tmp(&[("tool.cmd", b"@echo hi\r\n")]);
    let (c, o, _) = jt(d.path(), &["run", "--", "./tool"]);
    assert!(c == 0 && o.contains("hi"), "{o}");
}

#[test]
fn zero_failures_are_not_errors() {
    let body =
        "test result: ok. 8 passed; 0 failed\nfound 0 errors, 0 warnings\nnext\n10 failed\nend\n";
    let d = tmp(&[("log", body.as_bytes())]);
    let o = jt(d.path(), &["run", "--tail", "0", "--", JT, "read", "log"]).1;
    assert!(
        o.contains("10 failed") && !o.contains("0 failed\n1: ") && !o.contains("8 passed"),
        "{o}"
    );
    assert!(!o.contains("found 0 errors"), "{o}");
}

#[test]
fn timeout_stops_the_whole_process_tree() {
    let d = tmp(&[]);
    let jt_path = env!("CARGO_BIN_EXE_jt");
    let start = std::time::Instant::now();
    // jt running jt running sleep: the grandchild must die too.
    let (code, out, _) = jt(
        d.path(),
        &["run", "--timeout", "1", "--", jt_path, "run", "--", jt_path, "sleep", "30"],
    );
    assert_eq!(code, 124, "{out}");
    assert!(out.contains("timed out"), "{out}");
    assert!(start.elapsed() < std::time::Duration::from_secs(10));
}
