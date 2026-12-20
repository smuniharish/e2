# Transactions, Indexing and Query Plans

Engine-neutral guidance; for PostgreSQL specifics see the `postgresql-engineering` references.

## 1. Isolation anomalies
| Anomaly | What happens | Example |
|---|---|---|
| Dirty read | T1 reads data written by T2 that later rolls back | Report shows an order that never existed |
| Non-repeatable read | T1 reads a row twice and sees different committed values | Price changes between validation and charge in the same transaction |
| Phantom read | T1 re-runs a range query and sees new or vanished rows | Count of today's bookings changes within one transaction |
| Lost update | T1 and T2 read the same value, both write a computed value, one overwrite is lost | Two counter increments produce +1 |
| Read skew | T1 sees parts of the database at different points in time | Transfer between accounts appears to lose money mid-read |
| Write skew | T1 and T2 read an overlapping set, each writes a different row based on what it read, together violating an invariant | Two doctors both go off call because each saw the other on call |

## 2. Isolation levels in practice
The ANSI definitions are ambiguous and engines differ. Always check the specific engine.

| Level (as commonly implemented) | Prevents | Still allows (typical) |
|---|---|---|
| Read uncommitted | Nothing reliably | Dirty reads (some engines silently upgrade to read committed) |
| Read committed | Dirty reads | Non-repeatable reads, phantoms, lost updates on read-then-write, write skew |
| Repeatable read / snapshot isolation | Dirty and non-repeatable reads, read skew; often phantoms in MVCC engines | Write skew; lost update prevention varies (some engines abort, some allow without locking reads) |
| Serializable | All of the above for committed transactions | Transactions abort and must be retried |

Engine notes to verify for your version:
- PostgreSQL: default read committed; repeatable read is snapshot isolation that aborts on concurrent update of the same row; serializable uses SSI.
- MySQL InnoDB: default repeatable read; plain reads use a snapshot while locking reads (`FOR UPDATE`) read latest committed data and take next-key/gap locks; lost updates are possible with plain read-then-write.
- SQL Server: default read committed using locks unless read committed snapshot is enabled; snapshot isolation is a separate option.
- Distributed SQL databases often default to serializable or snapshot with their own retry semantics.

## 3. Choosing a concurrency control technique
| Problem | Techniques (prefer earlier ones) |
|---|---|
| Lost update on one row | Atomic update expression (`SET qty = qty - 1 WHERE qty >= 1`); pessimistic `SELECT ... FOR UPDATE`; optimistic version column (`UPDATE ... WHERE id = ? AND version = ?`, retry on zero rows) |
| Write skew across rows | Database constraint (unique, exclusion, check); lock a common parent row; materialize the conflict as a row to lock; serializable isolation with retries |
| Uniqueness under concurrency | Unique constraint and handle the violation; never "check then insert" without a constraint |
| Idempotent requests | Idempotency key with unique constraint storing the result |
| Queue or work claiming | Skip-locked row claiming or a purpose-built queue |
| Long business processes | Sagas with compensations rather than long database transactions |

Optimistic concurrency example:
```sql
UPDATE documents
SET body = :new_body, version = version + 1
WHERE id = :id AND version = :expected_version;
-- 0 rows affected => someone else updated; reload and retry or report a conflict
```

## 4. Locking and deadlocks
- Deadlocks arise when transactions acquire locks in different orders. Prevent with a global ordering (sort keys before locking), shorter transactions, and fewer locked rows.
- Lock escalation (in some engines) converts many row locks into a table lock; batch large updates.
- Hold no locks across network calls or user think time.
- Detect: engine deadlock logs and counters; alert on rate. Applications must retry deadlock victims with backoff.
- Lock waits: set statement and lock timeouts so stuck queries fail visibly.

## 5. Indexing theory
- B-tree style indexes support equality, range and ordered scans on a prefix of the key columns. Composite order: equality columns, then one range or sort column. Columns after the first range column cannot narrow the scan.
- Selectivity matters: an index helps when it narrows to a small fraction of rows or avoids a sort; for low-selectivity predicates a full scan is often cheaper.
- Covering indexes avoid table lookups by including all referenced columns.
- Hash indexes support equality only; inverted indexes (GIN-like) support membership and full-text; spatial and range indexes support overlap and distance; block-range indexes suit huge naturally ordered tables.
- Every index costs write amplification, storage, memory pressure and maintenance; measure the write path after adding one.
- Index foreign keys used in joins and in cascading deletes.
- Leading wildcard `LIKE '%x'`, functions on columns, implicit type casts and mismatched collations often defeat indexes.

Worked selection: query `WHERE tenant_id = ? AND created_at >= ? ORDER BY created_at DESC LIMIT 20` -> index `(tenant_id, created_at DESC)`; adding `status = ?` -> `(tenant_id, status, created_at DESC)`.

## 6. Reading query plans (engine-neutral)
1. Get the actual plan with runtime statistics (`EXPLAIN ANALYZE` in PostgreSQL and MySQL 8.0.18+, actual execution plans in SQL Server); run against production-like data volumes and distributions.
2. Find where time goes: nodes with the highest self time.
3. Compare estimated and actual row counts; large mismatches point to statistics or correlation problems.
4. Check access paths: full scans on large tables with selective filters, index scans with many rows filtered afterwards.
5. Check join algorithms against input sizes: nested loops with large outer inputs are a classic failure.
6. Check memory spills in sorts, hashes and aggregations.
7. Fix the root cause (statistics, index, query shape, schema) and capture the before and after plan.

## 7. Diagnosing slow queries: procedure
1. Confirm the symptom with metrics: which query, which percentile, since when, correlated with deploys or data growth.
2. Rank queries by total time (frequency times mean), not by worst single execution.
3. Separate wait from work: lock waits, I/O waits, CPU, network round trips; a fast query executed 500 times per request (N+1) looks fine individually.
4. Get the plan with actual statistics; apply the plan-reading steps.
5. Check concurrency effects: lock contention, connection pool exhaustion, replication or vacuum interference.
6. Form one hypothesis, change one thing, measure under realistic concurrency.
7. Guard against regression: add the query to a performance test or plan-regression check and keep monitoring.

Common fixes by symptom:
| Symptom | Likely cause | Fix |
|---|---|---|
| Slow only for some parameter values | Skewed data, cached generic plan | Statistics on skewed column, per-value plans, query rewrite |
| Slow after data growth | Plan crossover (nested loop to hash), missing index now matters | Re-examine plan, add index, update statistics |
| Fast alone, slow under load | Lock contention, I/O saturation, pool exhaustion | Shorten transactions, reduce lock scope, scale reads, tune pool |
| Many small fast queries per request | N+1 access pattern | Batch fetch with `IN`/`ANY`, joins, data loader patterns |
| Deep `OFFSET` pagination slow | Scans and discards rows | Keyset pagination |
