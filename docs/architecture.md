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
│   │   ├── text.rs            patterns, UTF-8 reading, atomic writing
│   │   └── walk.rs            file walking
│   └── commands/
│       ├── fs/                ls, find
│       ├── text/              grep, read, sub
│       ├── run/               run
│       └── meta/              help, init
└── tests/
    ├── common/                test helpers
    ├── fs/
    ├── text/
    ├── run/
    └── meta/
```

Dependencies point one way: `cli` calls `commands`, `commands` use `base`. Commands return lines; only `base/output.rs` prints them.
