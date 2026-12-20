# Orchestration, Idempotent Tasks, Retries and Backfills

Examples are orchestrator-neutral; map them to your tool (for example Airflow, Dagster, Prefect, cloud workflow services). Verify parameter names against the installed version.

## 1. DAG design rules
- One task does one unit of work with a clear input, output and idempotency key (usually the data interval or partition).
- Tasks are parameterized by the logical data interval, never by "now". A run for 2026-12-19 must produce the same output whether it runs today or in a year.
- Dependencies follow data, not schedules: a task waits for its input dataset or partition to be ready (dataset/asset triggers or sensors with timeouts), not for an assumed clock time.
- Keep orchestration code free of heavy computation; push work to the engine (warehouse, Spark, containers).
- Prefer fewer, meaningful tasks over hundreds of micro-tasks; scheduler overhead and failure surface grow with task count.
- Make the DAG structure static and deterministic; dynamic fan-out should derive from data listings with bounded size.
- Version pipelines with the transformation code; deploy through CI with tests.

## 2. Idempotent task patterns
| Pattern | SQL or mechanism | Use when |
|---|---|---|
| Partition overwrite | Replace the partition for the interval atomically | Output partitioned by the interval |
| Delete-then-insert in one transaction | `BEGIN; DELETE ... WHERE d = :ds; INSERT ... WHERE d = :ds; COMMIT;` | Engine supports multi-statement transactions |
| Merge/upsert on unique key | `MERGE INTO target USING source ON key ...` or `INSERT ... ON CONFLICT` | Late updates to existing keys |
| Write to temp then swap | Build `table__new`, validate, rename or repoint view | Full rebuilds with a quality gate |
| Deterministic file names | `part-<interval>-<hash>.parquet` overwritten on rerun | File outputs without a table format |
| Side-effect ledger | Record `(task, interval, external_id)` before calling an external API; skip if present | Notifications, API pushes |

Anti-patterns: `INSERT INTO ... SELECT` without removing prior output for the interval; appending to files on retry; using `CURRENT_DATE` inside transformations; generating surrogate keys randomly on each run when downstream joins depend on them.

Delete-then-insert example:
```sql
BEGIN;
DELETE FROM mart.daily_revenue WHERE revenue_date = DATE '2026-12-19';
INSERT INTO mart.daily_revenue (revenue_date, store_id, revenue)
SELECT order_date, store_id, sum(net_amount)
FROM mart.fct_order_line
WHERE order_date = DATE '2026-12-19'
GROUP BY order_date, store_id;
COMMIT;
```

## 3. Retries and failure handling
| Failure | Retry? | Policy |
|---|---|---|
| Transient (timeouts, 429/503 from APIs, preempted workers) | Yes | Exponential backoff with jitter, bounded attempts (for example 3 to 5), respect `Retry-After` |
| Upstream data not ready | Wait, not fail fast | Sensor or trigger with a timeout that alerts when SLA is at risk |
| Data quality failure | No automatic retry | Stop, quarantine, alert owner |
| Code bug or schema mismatch | No | Fail, alert, fix, then rerun the interval |
| Partial success in a non-idempotent step | Dangerous | Make the step idempotent before enabling retries |

Other controls:
- Task-level timeouts so hung tasks fail and alert rather than hold slots.
- Concurrency limits per pipeline and per shared resource (pools) to protect sources and warehouses.
- SLA or deadline alerts on dataset freshness, not only on task failure.
- Alert routing to the owning team with run link, interval and error class; avoid alerting on each retry.

## 4. Backfills
Backfill reasons: new pipeline with history, logic fix, recovered source data, schema change.

Procedure:
1. Define the exact interval range and the reason; estimate cost and duration from a single-interval run.
2. Confirm tasks are idempotent and parameterized by interval; dry-run one old interval and compare with existing output.
3. Protect sources and shared compute: limit concurrency, run off-peak, use separate queues or pools.
4. Decide on output strategy: overwrite in place (consumers see changing history), or write to a new version and switch atomically after validation.
5. Run in chronological order when outputs depend on previous intervals (cumulative tables, SCD type 2); otherwise run in parallel within limits.
6. Run the same quality gates as normal runs; reconcile totals per interval against source or previous output with an expected-difference explanation.
7. Notify consumers of restated history with the interval range and reason.
8. Record the backfill (who, when, why, range, code version) for audit.

Guardrails: never start an unbounded backfill (for example catch-up of years of intervals triggered by re-enabling a paused DAG without limits); disable automatic catch-up or cap it; cap total cost before starting.

## 5. Dependencies across teams
- Publish datasets with readiness signals (dataset events, success markers, partition registration) rather than letting consumers poll for files.
- Express cross-pipeline dependencies on datasets, not on other teams' task ids.
- Contracts define the readiness time consumers can rely on; missing it is an SLO breach for the producer.

## 6. Testing pipelines
| Level | What to test |
|---|---|
| Unit | Transformation functions and SQL logic on small fixtures, including nulls, duplicates, time zone boundaries, empty inputs |
| Contract | Output schema and data tests against generated or sampled data |
| Integration | End-to-end run on a staging environment with representative volumes |
| Idempotency | Run the same interval twice; outputs identical |
| Recovery | Kill a run mid-way; rerun; outputs correct and no duplicates |
| Late data | Inject late records; confirm reprocessing window or correction path handles them |
| Performance | Peak-volume interval within the freshness budget |

## 7. Runbook essentials per pipeline
- Purpose, owner, consumers, SLA.
- How to rerun an interval safely and how to backfill a range.
- Known failure modes with remedies.
- How to pause publication and mark data as suspect.
- Contacts for upstream sources.
