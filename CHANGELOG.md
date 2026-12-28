# Changelog

## Unreleased

- New command `edit`: several exact line blocks in one file, all or nothing.
- New commands `cp`, `mkdir`, `rm`, `info`, `size`, `ps`, `kill`, `up`.
- `run --timeout` stops the program and what it started (exit 124).
- New commands `wc` and `sleep`.
- `grep` takes several paths.
- The guide asks agents for one command per call.

## 0.1.1 (2026-12-28)

- New command `has`: check that programs and files exist.
- `run` no longer treats "0 failed" or "0 errors" as findings.

## 0.1.0 (2026-12-28)

- Commands `ls`, `find`, `grep`, `read`, `sub`, `run`, `init`, `help --ai`.
- Global options `--root`, `--limit`, `--offset`, `--json`.
