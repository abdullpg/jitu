# Changelog

## 0.3.0 (2026-12-28)

- `sub` and `grep` accept text that starts with "-".
- `jt hook` and `jt init --agent claude --hook`: Claude Code turns back long chains and heredocs into python or cat.
- `grep --exclude`, `run --env`.
- The guide states its rules as required.

## 0.2.0 (2026-12-28)

- New commands `edit`, `cp`, `mkdir`, `rm`, `info`, `size`, `ps`, `kill`, `up`, `sys`, `wc`, `sleep`.
- `run --timeout` stops the program and what it started (exit 124).
- `grep` takes several paths.
- The guide asks agents for one command per call.
- Faster directory walks, `size`, binary skipping and large results.

Fixes from an audit:

- `up` refuses names that would remove a package or name a file.
- `init` refuses links, ignores markers in prose and keeps CRLF.
- `cp` does not write through links inside the destination.
- `rm` also refuses share paths and anything inside `.git`.
- Control characters are never printed raw.
- `size` and `cp` no longer overflow on deep trees.
- Programs are not looked up in the current folder.
- `grep` and `read` handle UTF-16; unreadable files are reported.
- `run` notices more failures and always fits `--limit`.
- Git Bash path rewriting is refused instead of written.

## 0.1.1 (2026-12-28)

- New command `has`: check that programs and files exist.
- `run` no longer treats "0 failed" or "0 errors" as findings.

## 0.1.0 (2026-12-28)

- Commands `ls`, `find`, `grep`, `read`, `sub`, `run`, `init`, `help --ai`.
- Global options `--root`, `--limit`, `--offset`, `--json`.
