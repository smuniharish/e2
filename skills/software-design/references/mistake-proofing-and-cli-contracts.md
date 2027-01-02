# Mistake-proofing and CLI contracts

Two design techniques that make correct use the easy path: mistake-proofing code and APIs, and stable contracts for command-line tools used by people, scripts and agents.

## 1. Mistake-proofing (poka-yoke) for code and APIs

Mistake-proofing uses a design feature that either makes an error impossible or makes it obvious immediately. Prefer stronger controls, in the same spirit as the safety hierarchy of eliminating a hazard before relying on warnings and procedures.

### Control ladder (strongest first)

| Level | Meaning | Code and API examples |
|---|---|---|
| 1. Eliminate | Remove the step or choice that allows the error | Derive a value instead of asking for it; remove an unsafe mode; one function instead of a required call pair |
| 2. Prevent (control) | The wrong action cannot be expressed or cannot proceed | Distinct types for IDs and units; enums instead of strings; builders that require mandatory fields; constructors that reject invalid state; database constraints; type-state APIs where `send()` exists only on a connected object |
| 3. Make correct easy | Defaults and shapes that lead to the right action | Safe defaults, named arguments, one obvious entry point |
| 4. Detect at source | Check before the step runs and stop if conditions are wrong | Pre-condition validation, schema validation at the boundary, dry-run with a diff, pre-commit and CI checks |
| 5. Warn | Signal the error but allow continuing | Deprecation warnings, lint warnings, confirmation prompts |
| 6. Document | Tell people what not to do | Comments, README notes |

**Should:** choose the highest feasible level for each identified error; when a lower level is chosen, record why the higher ones were not feasible.

**Should:** reject documentation-only fixes for errors that have already happened or have serious consequences; a note in a README does not stop the next occurrence. Documentation accompanies a control, it does not replace it.

### Three detection lenses

Use these to find where a check belongs:

- **Contact (property) check:** inspect a characteristic of the input itself. Examples: validate that a file is the expected format by its header, a currency amount has a currency code, a timestamp has a time zone.
- **Fixed-value (count) check:** confirm the expected number of items. Examples: a batch job asserts the rows processed equal the rows read; a migration asserts the expected row count; a release asserts the artefact count matches the manifest.
- **Step-sequence (motion) check:** confirm steps happen in the required order. Examples: a state machine that rejects `ship` before `pay`; a deployment tool that refuses to promote an artefact that has not passed the earlier stage; a transaction that must be opened before writes.

### Procedure

1. Map the use flow and list where errors occur or would be costly (hand-offs, manual steps, irreversible actions).
2. For each error, trace back to its source.
3. Pick the highest feasible control level, using the three lenses for detection controls.
4. Test the control by deliberately attempting the error.
5. Record the control next to the error in the design notes.

## 2. CLI contracts

A command-line tool that scripts or agents call has a public interface: its commands, flags, output, exit codes and side effects. Treat changes to them like API changes (see [Interfaces, patterns and substitutability](interfaces-patterns-and-substitutability.md)).

### Interface conventions

- Follow platform conventions for options: short and long forms, `--` to end options, `--help` and `--version` on every command, output to a file via an explicit option.
- Write results to standard output, diagnostics and progress to standard error, and return documented exit codes (zero for success, non-zero distinguished by failure class).
- Detect whether output is a terminal; disable colour and interactive prompts when it is not, or when the user asks.

### Machine-readable output

- Offer `--json` (or an equivalent format flag) on every command that returns data.
- **Stable schema:** document the fields, keep names and types stable within a major version, add fields rather than renaming, and include a schema version. Never mix human text into JSON output.
- Errors in JSON mode are also structured (code, message, details) and exit codes stay meaningful.

### Discovery and ID resolution

- Provide list and search commands so callers can find objects without guessing.
- Accept a stable ID everywhere; if names are also accepted, resolve them to exactly one ID or fail with the candidates listed, never pick one silently.
- Echo the resolved ID in output so the caller can use it next time.

### Writes, dry runs and confirmation

- Every command that changes state supports `--dry-run`, printing what would change (and the same structure in JSON).
- Destructive actions ask for confirmation in interactive use and require an explicit flag (for example `--yes` or `--force`) in non-interactive use; state what was changed afterwards.
- Make writes idempotent or detect duplicates where retries are likely.

### Authentication

- Do not accept secrets as command-line argument values: they are visible to other processes and stored in shell history. Environment variables are also readable by other processes in some set-ups and are inherited by children.
- Prefer a credential file with restricted permissions, the operating system's credential store, standard input, or an interactive login flow that stores a token; document where credentials are kept and how to revoke them.
- Never print secrets in output, logs or error messages, including in verbose or debug mode.

### Installation and working-directory independence

- The tool runs when installed outside any source repository and from any working directory; it does not depend on relative paths to its own source, a development virtual environment or files in the current directory unless passed explicitly.
- Configuration lookup order (flags, environment, user config, system config) is documented.

### Smoke tests

**Should:** run release smoke tests from a fresh install in a temporary directory outside the repository, and from at least one other directory, covering `--help`, `--version`, one read command with `--json` parsed by a test, one write command with `--dry-run`, an invalid-argument exit code, and authentication failure without a secret in the output.
