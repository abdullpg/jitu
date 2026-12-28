//! A Claude Code `PreToolUse` hook that turns back long chains and script heredocs.
//! It reads the tool call as JSON on stdin; exit 2 blocks it. Anything it
//! cannot understand is let through.
use std::io::Read;

use serde_json::Value;

use crate::base::error::JtError;
use crate::base::output::{Found, Global};

#[derive(clap::Args)]
pub struct Args {}

const LIMIT: usize = 3;
/// Segments that only set things up, or belong to a loop or condition.
const NOT_COUNTED: &[&str] =
    &["cd", "export", "for", "while", "if", "do", "then", "else", "elif", "done", "fi", "esac"];
const SCRIPT_READERS: &[&str] = &["python", "python3", "py", "cat"];

struct Shell {
    /// Top-level segments, without quoted or bracketed text.
    segments: Vec<String>,
    script_heredoc: bool,
}

/// Just enough shell reading to tell separators from quoted text.
fn read_shell(command: &str) -> Shell {
    let chars: Vec<char> = command.chars().collect();
    let (mut segments, mut current) = (Vec::new(), String::new());
    let (mut open, mut heredocs, mut script_heredoc) = (Vec::new(), Vec::<String>::new(), false);
    let mut i = 0;
    while i < chars.len() {
        let (c, next) = (chars[i], chars.get(i + 1).copied());
        let top = open.is_empty();
        match (open.last().copied(), c) {
            (Some('\''), '\'') => {
                open.pop();
            }
            (Some('\''), _) => {}
            (_, '\\' | '`') => {
                i += 1;
            }
            (Some('"'), '"') => {
                open.pop();
            }
            (Some('"'), '$') if next == Some('(') => {
                open.push('(');
                i += 1;
            }
            (Some('"'), _) => {}
            // "&&" inside a `[[ ]]` test joins conditions, not commands.
            (_, '[') if next == Some('[') => {
                open.push('[');
                i += 1;
            }
            (Some('['), ']') if next == Some(']') => {
                open.pop();
                i += 1;
            }
            (_, '\'' | '"' | '(' | '{') => open.push(c),
            (Some('('), ')') | (Some('{'), '}') => {
                open.pop();
            }
            (_, '#') if i == 0 || chars[i - 1].is_whitespace() => {
                while chars.get(i + 1).is_some_and(|&c| c != '\n') {
                    i += 1;
                }
            }
            (_, '<') if next == Some('<') && chars.get(i + 2) != Some(&'<') => {
                let mut j = i + 2;
                while chars.get(j).is_some_and(|&c| "- \t'\"\\".contains(c)) {
                    j += 1;
                }
                let tag: String = chars[j..]
                    .iter()
                    .take_while(|c| c.is_ascii_alphanumeric() || **c == '_')
                    .collect();
                // A digit here is a shift, as in `1<<2`.
                if tag.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
                    script_heredoc |=
                        top && current.split_whitespace().any(|w| SCRIPT_READERS.contains(&w));
                    j += tag.len();
                    heredocs.push(tag);
                    if chars.get(j).is_some_and(|&c| c == '\'' || c == '"') {
                        j += 1;
                    }
                    i = j - 1;
                } else {
                    i += 2;
                }
            }
            (Some('<'), _) => {}
            (_, '\n') => {
                // Heredoc bodies are data, not commands.
                for tag in heredocs.drain(..) {
                    while i + 1 < chars.len() {
                        let line: String =
                            chars[i + 1..].iter().take_while(|&&c| c != '\n').collect();
                        i += line.chars().count() + 1;
                        if line.trim() == tag {
                            break;
                        }
                    }
                }
                if top && !current.trim_end().ends_with(['|', '&']) {
                    segments.push(std::mem::take(&mut current));
                }
            }
            (None, ';') => segments.push(std::mem::take(&mut current)),
            (None, '&') if next == Some('&') => {
                segments.push(std::mem::take(&mut current));
                i += 1;
            }
            (None, _) => current.push(c),
            _ => {}
        }
        i += 1;
    }
    segments.push(current);
    Shell { segments, script_heredoc }
}

fn counts(segment: &str) -> bool {
    let mut words = segment.split_whitespace().peekable();
    let Some(&first) = words.peek() else {
        return false;
    };
    !NOT_COUNTED.contains(&first) && !words.all(|w| w.contains('='))
}

fn refusal(command: &str) -> Option<String> {
    let shell = read_shell(command);
    if shell.script_heredoc {
        return Some("heredoc into python or cat".to_string());
    }
    let chained = shell.segments.iter().filter(|s| counts(s)).count();
    (chained >= LIMIT).then(|| format!("{chained} commands chained in one call"))
}

pub fn run(_: Args, _: &Global) -> Result<Found, JtError> {
    let mut input = String::new();
    let _ = std::io::stdin().read_to_string(&mut input);
    let call: Value = serde_json::from_str(&input).unwrap_or_default();
    let shell = matches!(call["tool_name"].as_str(), Some("Bash" | "PowerShell"));
    let command = call["tool_input"]["command"].as_str().filter(|_| shell);
    match command.and_then(refusal) {
        Some(reason) => {
            let fix = "use one command per call; create files with the Write tool; \
                       change files with jt edit or jt sub. \
                       rule: one command per call";
            Err(JtError::blocked(reason, fix))
        }
        None => Ok(Found { lines: Vec::new(), exit: 0 }),
    }
}
