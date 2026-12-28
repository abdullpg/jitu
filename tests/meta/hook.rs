use std::io::Write;
use std::process::{Command, Stdio};

use crate::common::{jt, tmp};

fn hook(input: &str) -> (i32, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_jt"))
        .arg("hook")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap(), String::from_utf8_lossy(&out.stderr).into_owned())
}

fn check(command: &str) -> i32 {
    let input = serde_json::json!({ "tool_name": "Bash", "tool_input": { "command": command } });
    hook(&input.to_string()).0
}

#[test]
fn blocks_long_chains_and_script_heredocs() {
    let blocked = [
        "jt read a; jt grep b c; jt grep d e",
        "ls\nwc -l a\ngrep x y",
        "a && b && c",
        "python - <<'EOF'\nprint(1)\nEOF",
        "cat > /tmp/v.py <<EOF\nx\nEOF",
        "cd ui && timeout 9 python3 <<-X\n\tx\n\tX",
    ];
    for command in blocked {
        assert_eq!(check(command), 2, "{command}");
    }
}

#[test]
fn allows_ordinary_commands() {
    let allowed = [
        "ls",
        "cd x && cargo test",
        "cd x && export A=1 B=2 && cargo test | grep error | head",
        "export A=\"$(pwd)/a;b\" PATH=x; cargo test; echo done",
        "grep 'a;b;c;d' f && echo \"x && y && z\"",
        "for f in *; do echo $f; done",
        "git commit -m \"$(cat <<'EOF'\nfix: a; b; c\n\nit's \"done\"\nEOF\n)\"",
        "jt edit f --write <<'EOF'\n@@old\na; b; c\n@@new\nd\n@@end\nEOF",
        "cargo build \\\n  --release \\\n  --locked  # a; b; c",
        "find . -exec rm {} \\; -o -name x \\;",
        "Get-Process | Select-Object Name,@{n='MB';e={1; 2; 3}}",
        "a 2>&1 && b &",
        "[[ -f a && -f b && -f c ]] && cargo test",
        "grep -c '[[:alpha:]]' f && ls [[:upper:]]*",
    ];
    for command in allowed {
        assert_eq!(check(command), 0, "{command}");
    }
}

#[test]
fn says_why_and_fails_open() {
    let input = r#"{"tool_name":"Bash","tool_input":{"command":"a; b; c"}}"#;
    assert!(hook(input).1.contains("one command per call"));
    for bad in ["", "not json", r#"{"tool_name":"Read","tool_input":{}}"#] {
        assert_eq!(hook(bad).0, 0, "{bad}");
    }
}

#[test]
fn init_installs_the_hook_once_and_keeps_settings() {
    let d = tmp(&[(".claude/settings.json", br#"{"theme":"auto","hooks":{"Stop":[]}}"#)]);
    let path = d.path().join(".claude/settings.json");
    let args = ["init", "--agent", "claude", "--hook"];
    assert_eq!(jt(d.path(), &args).0, 0);
    assert!(!std::fs::read_to_string(&path).unwrap().contains("jt hook"), "preview");
    for _ in 0..2 {
        assert_eq!(jt(d.path(), &[&args[..], &["--write"]].concat()).0, 0);
    }
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches("jt hook").count(), 1, "{text}");
    assert!(text.find("theme").unwrap() < text.find("Stop").unwrap(), "order kept: {text}");
    assert!(text.contains("Bash|PowerShell"), "{text}");

    std::fs::write(&path, "{ broken").unwrap();
    assert_eq!(jt(d.path(), &[&args[..], &["--write"]].concat()).0, 4);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ broken");
}
