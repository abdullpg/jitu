# jitu

Compact CLI for AI agents, in Rust. Everything in this repository is in English. Design: `docs/design.md`.

- Stack: Rust 2021, clap, ignore, globset, regex, similar.
- Test: `cargo test`. Lint: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`.
- Build: `cargo build --release`.
- New command: one file in `src/commands/<area>/`, register it in `src/cli/mod.rs`, test in `tests/<area>/`, update `src/commands/meta/ai.txt`.
