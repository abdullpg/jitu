# jitu

`jitu` is the project; `jt` is the command. ("Jitu" is Indonesian for *right on target*.)

A compact CLI for AI coding agents (and people): find, read, replace and run with the same syntax on Windows, Linux and macOS.

## Install

Download the archive for your system from the [latest release](https://github.com/abdullpg/jitu/releases/latest), unpack it and put `jt` on your `PATH`.

| System | File |
|---|---|
| Windows x86_64 / ARM64 | `jitu-x86_64-pc-windows-msvc.zip` / `jitu-aarch64-pc-windows-msvc.zip` |
| Linux x86_64 / ARM64 (static) | `jitu-x86_64-unknown-linux-musl.tar.gz` / `jitu-aarch64-unknown-linux-musl.tar.gz` |
| macOS Apple silicon / Intel | `jitu-aarch64-apple-darwin.tar.gz` / `jitu-x86_64-apple-darwin.tar.gz` |

Checksums are in `SHA256SUMS`. The binaries are not code-signed: macOS may need `xattr -d com.apple.quarantine jt`, and Windows SmartScreen may warn.

Or build from source with Rust:

```
cargo install --git https://github.com/abdullpg/jitu
```

## Use

```
jt ls                            directory tree
jt find "*.rs"                   find files
jt grep TODO src tests -C 2      search contents
jt read src/main.rs:1-20         numbered lines
jt diff old.rs new.rs            unified diff (exit 1 when equal)
jt wc src                        lines and bytes per file
jt info notes.txt                text or binary, encoding, line endings
jt size target                   what takes the space
jt has cargo ~/.ssh/config       do they exist? never reads content
jt sub old new src               preview a replacement (--write applies)
jt edit app.rs --from blocks     several exact edits, all or nothing
jt cp -r src backup              never overwrites without --force
jt mv old.rs new.rs              move or rename; never overwrites without --force
jt mkdir out/logs                parents included
jt rm -r build                   preview (--write removes)
jt run --timeout 60 -- cargo test    errors, warnings and tail only
jt run --clear-logs              remove saved run logs
jt sys                           OS, CPUs, free RAM, GPU
jt ps --sort cpu                 processes
jt kill 1234                     preview (--write kills)
jt up                            outdated packages
jt sleep 5                       same wait in every shell
```

`jt help --ai` lists every option.

## Connect an agent

Run this inside a project; without `--write` it only previews.

| Agent | Command |
|---|---|
| Codex, opencode, other `AGENTS.md` readers | `jt init --write` |
| Claude Code | `jt init --agent claude --write` |
| Gemini CLI | `jt init --agent gemini --write` |

Any agent that can run a shell command can use `jt`; `jt help --ai` prints the guide to paste anywhere else.

For Claude Code, `jt init --agent claude --hook --write` also adds a hook that rejects long command chains and heredocs into python or cat, so the rules are enforced rather than suggested.

## MCP server

`jt mcp` starts an MCP server on stdin/stdout with file, text, process and run commands as tools (write tools preview until `write` is true). In Claude Code:

```
claude mcp add jitu -- jt mcp
```

## Docs

[Design](docs/design.md) · [Architecture](docs/architecture.md) · [Output size](docs/benchmarks.md)

## Status

Early. CI tests Windows, Linux and macOS on x86_64 and ARM64. Not published to crates.io yet.

## License

[Apache-2.0](LICENSE). Contributions are accepted under the same license.
