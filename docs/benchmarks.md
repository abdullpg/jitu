# Output size (2026-12-28)

Measured on a private TypeScript repository, read-only, in characters of output (about 4 per token).

| Task | jt | Native tool | Result |
|---|---:|---:|---|
| Folder tree | 1725 | 19499 (`ls -R src`) | smaller, but only 2 levels deep |
| Deep tree of `src` | 1902 | 36567 (`rg --files src`) | smaller because truncated |
| Find `*.tsx` | 4509 | 8948 (`rg --files -g`) | smaller because truncated |
| Find `*.test.ts` | 4322 | 10052 (`rg --files -g`) | smaller because truncated |
| Rare grep | 1214 | 1203 (`rg -n -F`) | equal |
| Frequent grep | 8215 | 425986 (`rg -n -F`) | smaller because truncated |
| Grep with context | 3281 | 4112 (`rg -C 2`) | 20% smaller |
| Matching file list | 4430 | 5819 (`rg -l`) | 24% smaller |
| Small file read | 83 | 91 (`cat -n`) | equal |
| Replace preview | 3901 | 1214 (`rg -r`) | **3x larger**, it is a diff |

Most of the savings come from the default 100-line limit, not from the format: `rg ... | head -100` does nearly as well. Short results cost about the same as `rg`. How often a model misuses `jt` has not been measured. `jt help --ai` costs about 1000 characters per session.
