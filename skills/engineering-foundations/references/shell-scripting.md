# Shell scripting practice

Applies to POSIX shells, Bash and PowerShell. Confirm behaviour against the manual for the shell and version actually in use.

## 1. Quoting and interpolation
| Shell | Literal | Expands variables | Notes |
|---|---|---|---|
| POSIX sh and Bash | `'single'` | `"double"` | Unquoted expansions are split on `IFS` and glob-expanded; quote every expansion (`"$file"`, `"$@"`). Use arrays, not strings, to build argument lists. Globs and brace expansions do not expand inside quotes. |
| PowerShell | `'single'` | `"double"` | Only simple `$name` expands inline; member access and indexing need `$(...)`. Use `${name}` before a colon. The escape character is the backtick. Here-strings (`@'...'@`, `@"..."@`) must start and end on their own lines. |
| cmd.exe | none reliable | `%VAR%` | Avoid for new scripts; `^` escapes and delayed expansion make quoting error-prone. |

- **Should:** Never build a command by concatenating untrusted input into a string that another shell will parse; pass values as separate arguments or parameters.
- **Should:** When one shell invokes another (PowerShell calling Bash, SSH, `docker exec`), decide which layer expands each variable and quote for that layer only.

## 2. Fail-fast modes
| Shell | Setting | Caveats |
|---|---|---|
| Bash | `set -euo pipefail` | `-e` is ignored in `if`/`while` tests, in all but the last command of `&&`/`||` lists, in negated commands and, without `pipefail`, in all but the last pipeline stage. Functions called in those contexts also ignore it. Check critical commands explicitly. `-u` stops on unset variables. |
| PowerShell | `$ErrorActionPreference = 'Stop'`, `Set-StrictMode -Version Latest` | The default (`Continue`) reports non-terminating errors and carries on. Native executables signal failure through `$LASTEXITCODE`; check it, or use `$PSNativeCommandUseErrorActionPreference` where the version supports it. |

- **Should:** Add a cleanup trap (`trap ... EXIT` in Bash, `try`/`finally` in PowerShell) for temporary files and locks.

## 3. Object versus text pipelines
Bash pipes bytes: each stage parses text, so field positions, locale, whitespace and embedded newlines in names break pipelines. Use null-delimited output (`find -print0 | xargs -0`) or a structured format such as JSON with a proper parser. PowerShell pipes .NET objects: filter on properties (`Where-Object Length -gt 10000`) and format only at the end; piping formatted output (`Format-Table`) into further commands passes formatting objects, not data.

## 4. Portability
Declare the interpreter in the shebang (`#!/usr/bin/env bash` when Bash features are used; `#!/bin/sh` only for POSIX-only scripts). Avoid GNU-only flags when scripts run on macOS or BusyBox. Keep line endings LF for Unix shells. Prefer PowerShell 7 features only when the target hosts have it; Windows PowerShell 5.1 lacks `&&`, `||` and several operators.

## 5. Linting and dry runs
- **Should:** Lint Bash and sh scripts with ShellCheck and PowerShell with PSScriptAnalyzer in CI; justify each suppression inline.
- **Should:** Give every destructive script a preview mode: PowerShell functions declare `SupportsShouldProcess` so `-WhatIf` and `-Confirm` work; Bash scripts take a `--dry-run` flag that prints the actions (paths, resources, counts) without executing them. Review the preview output before the real run and scope deletions to an explicit target list, never a computed wildcard at a root path.
