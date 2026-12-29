# Architecture

```
jitu/
├── .github/workflows/ci.yml   test and build six targets
├── docs/                      design, architecture, benchmarks
├── src/
│   ├── main.rs
│   ├── cli/                   arguments and dispatch
│   ├── base/                  shared foundation
│   │   ├── error.rs           error codes and exit codes
│   │   ├── filter.rs          globs
│   │   ├── output.rs          global options, paging, JSON
│   │   ├── parallel.rs        ordered parallel map for file scans
│   │   ├── text.rs            patterns, UTF-8 reading, atomic writing
│   │   ├── walk.rs            file walking
│   │   └── which.rs           program lookup on PATH
│   └── commands/
│       ├── fs/                ls, find, has, cp, mv, mkdir, rm, info, size
│       ├── text/              grep, read, diff, edit, sub, wc
│       ├── proc/              ps, sys, kill, up
│       ├── run/               run, sleep
│       └── meta/              help, init, hook, mcp
└── tests/
    ├── common/                test helpers
    ├── fs/
    ├── text/
    ├── proc/
    ├── run/
    └── meta/
```

Dependencies point one way: `cli` calls `commands`, `commands` use `base`. Commands return lines; only `base/output.rs` prints them. `jt mcp` exposes each command as a tool and runs the same binary as a child process.
