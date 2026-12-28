# jitu

`jitu` is the project; `jt` is the command. ("Jitu" is Indonesian for *right on target*.)

A compact CLI for AI coding agents (and people): find, read, replace and run with the same syntax on Windows, Linux and macOS.

## Install

```
cargo install --git https://github.com/abdullpg/jitu
```

## Use

```
jt ls                          directory tree
jt find "*.rs"                 find files
jt grep TODO src -C 2          search contents
jt read src/main.rs:1-20 README.md
jt sub old new src             preview a replacement
jt sub old new src --write     apply it
jt run -- cargo test           errors, warnings and tail only
```

## Connect an agent

Run this inside a project; without `--write` it only previews.

| Agent | Command |
|---|---|
| Codex, opencode, other `AGENTS.md` readers | `jt init --write` |
| Claude Code | `jt init --agent claude --write` |
| Gemini CLI | `jt init --agent gemini --write` |

Any agent that can run a shell command can use `jt`; `jt help --ai` prints the guide to paste anywhere else.

## Docs

[Design](docs/design.md) · [Architecture](docs/architecture.md) · [Output size](docs/benchmarks.md)

## Status

Early. CI tests Windows, Linux and macOS on x86_64 and ARM64. Not published to crates.io yet.

## License

[Apache-2.0](LICENSE). Contributions are accepted under the same license.
