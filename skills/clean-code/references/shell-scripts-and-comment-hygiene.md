# Shell scripts and comment hygiene

Two local-quality topics that the core skill only touches: writing shell scripts that fail safely, and keeping markers, declaration comments and tool directives honest across a codebase.

## 1. Shell scripts

### When shell is the wrong tool
- **Should:** Keep shell for short glue: launching programs, moving files, thin wrappers. Move to a general-purpose language when a script grows past roughly a hundred lines, needs data structures beyond arrays, parses structured data (JSON, CSV with quoting), or has control flow a reviewer cannot follow at a glance.
- **Should:** Decide the dialect up front. Declare it in the shebang (`#!/bin/sh` for POSIX, `#!/usr/bin/env bash` for bash) and do not use bash features (`[[ ]]`, arrays; `local` is also outside POSIX) under a POSIX shebang. `set -o pipefail` is in POSIX.1-2024, but older `/bin/sh` implementations may lack it, so check your target shells before relying on it.

### Strict mode and its limits
`set -euo pipefail` (bash, and POSIX.1-2024 shells) helps but is not a safety net:
- `-e` (errexit) is suppressed for a command tested by `if`, `while`, `until`, `!`, or on the left of `&&`/`||`, and for any command in a function called from one of those contexts. A failing call inside `if myfunc; then` does not stop the function.
- Without `pipefail` (off by default) a pipeline's status is its last command's status, so `curl ... | tee out` hides a failed download.
- `-u` treats unset variables as errors; use `${VAR:-default}` deliberately where absence is legal.
- Command substitution in `local x=$(cmd)` or `export x=$(cmd)` returns the status of `local`/`export`, masking `cmd`'s failure; declare then assign.

**Should:** Enable strict mode, then still check the status of commands whose failure matters explicitly, and add `trap '...' ERR` if you need a message with the failing line before exit.

### Quoting, word splitting and globbing
- **Should:** Quote every expansion (`"$var"`, `"$(cmd)"`, `"${arr[@]}"`) unless splitting is intended and commented.
- Use `"$@"` to forward arguments, not `$*`.
- Build argument lists in arrays, not strings, so values with spaces survive: `args=(--name "$name"); tool "${args[@]}"`.
- Prefix globs that could match names beginning with `-`: `rm -- ./*.tmp`.
- Read lines safely: `while IFS= read -r line; do ...; done < file`. A `cmd | while read` loop runs in a subshell, so variables set inside it are lost afterwards; use process substitution or redirect from a file.

### eval and dynamic code
- **Should:** Avoid `eval`, `source` of untrusted files and `bash -c "$string"` built from input. Use arrays, `case` dispatch or an allowlist instead. If `eval` is unavoidable, document why and what guarantees the input is trusted.

### Temporary files and cleanup
- **Should:** Create temporary files and directories with `mktemp` (or `mktemp -d`), never names built from `$$` or timestamps, which are predictable and allow symlink races in shared directories. `mktemp` creates the file with owner-only permissions.
- Register cleanup immediately after creation: `tmp=$(mktemp -d); trap 'rm -rf -- "$tmp"' EXIT`. One `EXIT` trap that removes everything the script created avoids leaks on early exit.
- Guard destructive commands against empty variables: `rm -rf -- "${dir:?}"/build`.

### Errors and output
- Write diagnostics to stderr (`>&2`) and keep stdout for data the caller may parse; return non-zero on failure and document exit codes for scripts used by automation.

### Verification
- **Should:** Run ShellCheck on every script in CI with no unexplained suppressions; a suppression (`# shellcheck disable=SCxxxx`) carries a one-line reason.
- Run the script under the declared shell in CI, including a path with spaces in a file name and an empty-input case.
- For POSIX scripts, test under a minimal POSIX shell (for example `dash`) as well as bash.

## 2. Comment hygiene beyond "why, not what"

### TODO, FIXME and similar markers
- **Should:** Every `TODO`/`FIXME`/`HACK` names an owner or tracking issue and states the condition for removal, for example `TODO(#1234): remove fallback once all clients send v2 headers`. A marker without an owner or issue is either fixed now, turned into an issue, or deleted.
- Do not use markers for work that blocks correctness; that is a defect to fix or an issue to raise before merge.
- Treat the count of unowned markers as a code-health signal in review, not a target to game.

### Declaration-level documentation contracts
- **Should:** For public functions, classes, modules and scripts, document the contract the signature cannot express: preconditions, units, ownership of returned resources, side effects (I/O, global state, environment variables read or written), errors raised or exit codes, and thread-safety. Do not restate parameter names and types that the signature already shows.
- Keep the contract next to the declaration in the language's standard doc-comment form so tooling can surface it, and update it in the same change that alters behaviour.

### Tool directives
Lint suppressions, type-checker ignores, coverage exclusions and formatter-off blocks are comments that change tool behaviour.
- **Should:** Scope each directive to the narrowest line or rule, name the specific rule, and give a reason after the directive.
- Turn on the tool's "unused directive" reporting (most linters and type checkers have an option that reports suppressions that no longer suppress anything) so stale directives fail CI rather than silently hiding future problems.

### Repository-wide comment audit
Run occasionally or before a major release; report findings, do not mass-delete:
1. Inventory markers (`TODO`, `FIXME`, `HACK`, `XXX`) and directives (linter, type checker, coverage) with file and line.
2. Classify each: owned and current; unowned; references a closed or missing issue; stale directive (reported unused by the tool); commented-out code.
3. Sample doc comments on changed or high-traffic public APIs and check them against behaviour and tests.
4. Report counts with denominators per category and a short list of highest-risk items (suppressions on security or correctness rules, contracts that contradict code).
5. Fix in small, separate changes; each directive removal is verified by running the tool.
