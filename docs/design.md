# Design

`jt` (project `jitu`) is one binary that AI coding agents use instead of `ls`, `find`, `grep`, `cat`, `sed` and noisy build output, with the same syntax on Windows, Linux and macOS.

## Rules

1. Shape: `jt <command> <target> [path] [options]`.
2. Plain, compact text by default; `--json` on request. No color, pager or prompts.
3. Output is bounded and says how to get the rest.
4. Text is literal unless `--regex`.
5. Anything that replaces text or removes files previews first and needs `--write`. Copy, move and mkdir act directly and never overwrite without `--force`.
6. Errors name a cause and a fix.

## Non-goals

A new shell or scripting language, full GNU option compatibility, BSD and mobile platforms.

## MCP server

`jt mcp` speaks MCP over stdin/stdout. Each tool runs the matching `jt` command
in a child process, so options and previews behave exactly as in the CLI.

## Known limits

- `run` keeps its full log in the temp folder for a day, then prunes it on the next
  run; `--clear-logs` removes them all. Delete the log yourself if the output was sensitive.
- On Windows `run --timeout` can miss a grandchild whose parent already exited.
- A move across disks copies first, then removes the source; if removing fails the copy stays.
- A ranged `read` stops at the last requested line, so bytes after it are not checked
  for UTF-8 or NUL.
- `sub` writes each file atomically, but not the whole set at once.
- Rewriting a file drops hard links, ACLs, extended attributes and the Windows hidden attribute.
- With `--regex` on a file that mixes line endings, `\n` does not match `\r\n`.
- A path glob is relative to `--root`, not to the directory argument.
