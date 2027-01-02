# Batch job output contract

An output contract for command-line jobs that process many items (migrations, backfills, bulk API calls, data fixes). Operators and automation must be able to tell, from live output and the final status alone, what happened.

## 1. Streams
- **stdout** carries only the job's data product (results a caller may pipe or parse), or nothing.
- **stderr** carries diagnostics: start, progress, per-item failures and the summary. It is never fully buffered, so progress appears promptly even when stdout is redirected to a file.
- When output is machine-consumed, emit one structured record per line (for example JSON) with a `type` field; keep human formatting for interactive terminals only.

## 2. Records
| Record | When | Fields |
|---|---|---|
| start | once, before work | job name and version, run id, parameters (redacted), input source, total items if known, dry-run flag |
| progress | at a fixed interval of time or items, not per item for large jobs | processed, succeeded, failed, skipped, total or `unknown`, elapsed, rate |
| item-failure | per failed item | item key (not the full payload), error class, short message, retryable yes/no |
| summary | once, always, including after interruption | final counters, duration, exit status, where failed keys were written |

- **Unknown totals:** report `total: unknown` and omit percentages and time-to-complete rather than guessing.
- **Redaction:** never write secrets, tokens or personal data into any record; identify items by stable keys or hashes.
- Failed item keys go to a file or the summary so a rerun can target only them.

## 3. Invariants
- **Should:** Counters reconcile: `processed = succeeded + failed + skipped`, and at the end `processed = total` when the total is known; a mismatch is itself reported as an error.
- **Should:** Preserve the exit status: exit `0` only when every item succeeded or was intentionally skipped; a documented non-zero status for partial failure and another for abort. Adding progress output, wrappers or pipes must not change the status (in shell pipelines enable `pipefail` or check each stage).
- The summary record is written on normal completion, on handled errors and on interrupt signals (via a cleanup handler), so a killed job still says how far it got.

## 4. Verification
- Run the job against a small fixture with a known mix of successes, failures and skips; assert the counters, the failed-key list and the exit status.
- Check live output by running with stdout redirected to a file and confirming progress still appears on stderr during the run.
- Check that a forced interruption still produces a summary and a non-zero status.
