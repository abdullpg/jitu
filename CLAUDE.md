# jitu

Compact CLI for AI agents, in Rust. Everything in this repository is in English. Design: `docs/design.md`.

- Stack: Rust 2021, clap, ignore, globset, regex, similar.
- Test: `cargo test`. Lint: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`.
- Build: `cargo build --release`.
- New command: one file in `src/commands/<area>/`, register it in `src/cli/mod.rs`, test in `tests/<area>/`, update `src/commands/meta/ai.txt`.

<!-- jitu:start -->
## jt

You MUST use `jt` instead of ls, find, grep, cat, head, tail and sed, and MUST run builds and tests with `jt run --`. These rules are not optional:

1. One command per tool call. Never chain with `;` or `&&`.
2. Never feed a heredoc to python or cat. Create files with your file tool.
3. Change files with `jt edit` or `jt sub`, never with a throwaway script.

```
jt (jitu): compact file and build tool, same syntax on Windows, Linux, macOS.

jt ls [dir] [--depth N] [--all]        tree (depth 2), respects .gitignore
jt find <glob> [dir] [--type f|d]      glob without "/" matches names
jt has <program|path>...               exists? never reads content; exit 1 if missing
jt grep <text> [path]... [-i] [-C N] [--files]
       [--glob G] [--exclude G]... [--regex]
jt read <file>[:from[-to]]... [--tail N]   numbered lines
jt diff <old> <new> [-C N]             unified diff; exit 1 when files are equal
jt wc <path>...                        lines, bytes, name; total
jt sub <old> <new> <path> [--write] [--expect N] [--glob G] [--regex]
       [--old-file F] [--new-file F]   F replaces that argument, "-" = stdin
jt run [--tail N] [--timeout S] [--env A=1]... [--clear-logs] -- <program> [args]
                                       only errors, warnings, tail; log kept a day,
                                       --clear-logs removes all jt run logs
jt edit <file> [--from F] [--write]    several edits, all or nothing; blocks on stdin:
                                       @@old, lines, @@new, lines, @@end
jt cp <from> <to> [-r] [--force]       never overwrites without --force
jt mv <from> <to> [--force]            move or rename; never overwrites without --force
jt mkdir <dir>...                      parents included
jt rm <path>... [-r] [--write]         previews until --write
jt info <file>...                      text or binary, encoding, line endings
jt size [dir]                          bytes per entry, biggest first
jt ps [name] [--sort mem|cpu]          pid, memory, CPU seconds, name
jt sys                                 OS, CPUs, free RAM, GPU
jt kill <pid>... [--write] [--force]   previews until --write
jt up [package]... [--write]           list outdated; upgrade the named ones
jt sleep <seconds>                     wait, up to 3600
jt init [--agent agents|claude|gemini|all] [--write] [--hook]
jt hook                                Claude Code PreToolUse check (init --hook)
jt mcp                                 MCP server on stdin/stdout; commands as tools

Text is literal unless --regex (Rust regex; $1 or ${1} in <new>, $$ for $).
sub only previews until --write. Use --expect N to guard the match count.
For quotes or multi-line text use --old-file / --new-file.
Text may start with "-". If it equals an option name, put options first, then --.
Git Bash rewrites arguments that start with "/": prefix MSYS_NO_PATHCONV=1.
Windows PowerShell 5.1 drops quotes and non-ASCII from arguments and pipes:
put such text in a UTF-8 file (--old-file, --new-file, --from).
Create files with your file tool, not a shell heredoc. To change files use
jt edit or jt sub, not a throwaway script.
find, grep, wc and sub skip what .gitignore excludes. --root is not a sandbox.
In --regex text, "\n" matches any line break; "\r" never matches.
One command per call: do not chain with ";" or "&&". Make separate calls,
and use the multi-file forms of read and grep.

Global (before any "--"): --root DIR, --limit N (default 100), --offset N, --json
Truncated output ends with "... K more: --offset N".
Errors: "error[CODE]: cause" then "fix: suggestion".
Exit: 0 ok, 1 no match, 2 usage, 3 read/write/permission, 4 refused.
jt run returns the program's exit code.
```
<!-- jitu:end -->
