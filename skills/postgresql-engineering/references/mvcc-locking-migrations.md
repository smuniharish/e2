# MVCC, Locking and Migrations in PostgreSQL

Freshness: verify against current PostgreSQL documentation for your major version; last reviewed 2026-12.

## 1. MVCC, vacuum and bloat

### How dead tuples accumulate
Every `UPDATE` creates a new row version and every `DELETE` marks a version dead. Dead versions can be removed only once no running snapshot can still see them. The oldest snapshot still needed is the **xmin horizon**; anything holding it back causes bloat everywhere in the database (or cluster, for shared catalogs and physical replicas with feedback).

Common horizon blockers:
```sql
-- long transactions and idle-in-transaction sessions
SELECT pid, usename, state, now() - xact_start AS xact_age, backend_xmin, left(query, 80)
FROM pg_stat_activity
WHERE backend_xmin IS NOT NULL
ORDER BY age(backend_xmin) DESC LIMIT 10;

-- replication slots (inactive slots also retain WAL)
SELECT slot_name, slot_type, active, xmin, catalog_xmin,
       pg_size_pretty(pg_wal_lsn_diff(pg_current_wal_lsn(), restart_lsn)) AS retained_wal
FROM pg_replication_slots;

-- forgotten two-phase transactions
SELECT gid, prepared, owner FROM pg_prepared_xacts;
```
Physical standbys with `hot_standby_feedback = on` also report their oldest snapshot to the primary.

### Autovacuum triggering and tuning
A table is vacuumed when dead tuples exceed `autovacuum_vacuum_threshold + autovacuum_vacuum_scale_factor * reltuples` (defaults 50 and 0.2). For a 500 million row table, 20 percent is 100 million dead rows before vacuum starts, which is far too late. Version 18 adds `autovacuum_vacuum_max_threshold` (default 100,000,000) as a cap on that value, which helps only the very largest tables. Tune hot large tables individually:
```sql
ALTER TABLE events SET (
  autovacuum_vacuum_scale_factor = 0.01,
  autovacuum_vacuum_threshold = 10000,
  autovacuum_analyze_scale_factor = 0.02
);
```
Insert-only tables also need vacuum (for visibility map and freezing); newer versions trigger it by insert count (`autovacuum_vacuum_insert_threshold`, `autovacuum_vacuum_insert_scale_factor`). If autovacuum cannot keep up, raise `autovacuum_vacuum_cost_limit` or worker count after confirming I/O headroom.

Monitoring:
```sql
SELECT relname, n_live_tup, n_dead_tup,
       round(100.0 * n_dead_tup / nullif(n_live_tup + n_dead_tup, 0), 1) AS dead_pct,
       last_autovacuum, last_autoanalyze
FROM pg_stat_user_tables
ORDER BY n_dead_tup DESC LIMIT 20;
```

### Transaction ID wraparound
```sql
SELECT datname, age(datfrozenxid) AS xid_age FROM pg_database ORDER BY xid_age DESC;
SELECT relname, age(relfrozenxid) AS xid_age FROM pg_class
WHERE relkind IN ('r', 'm', 't') ORDER BY xid_age DESC LIMIT 10;
```
Autovacuum starts anti-wraparound vacuums when age exceeds `autovacuum_freeze_max_age` (default 200 million). Alert well before warnings appear (for example at 40-50 percent of the roughly 2 billion limit). Anti-wraparound vacuums cannot be cancelled by lock conflicts in the usual way and may block DDL; do not kill them repeatedly. Remove horizon blockers first, then let vacuum finish. Treat an approaching hard limit as an incident and escalate.

### Bloat remediation
| Situation | Remedy | Lock impact |
|---|---|---|
| Index bloat | `REINDEX INDEX CONCURRENTLY idx` | Online; needs extra space; may leave invalid index on failure |
| Table bloat, can afford downtime | `VACUUM FULL tbl` or `CLUSTER` (version 19 unifies both as `REPACK`) | `ACCESS EXCLUSIVE` for the duration |
| Table bloat, online | `REPACK (CONCURRENTLY) tbl` from version 19; before that the `pg_repack` extension (if available on your platform) | Brief exclusive locks; needs free space for a full copy |
| Ongoing bloat from updates | Lower `fillfactor` to enable HOT updates, avoid indexing frequently updated columns | Applies to new pages |

Measure before acting: `pgstattuple` gives exact figures; estimation queries are approximate.

## 2. Isolation behaviour in PostgreSQL

| Level | Snapshot | Anomalies possible | On concurrent update of the same row |
|---|---|---|---|
| Read committed (default) | Per statement | Non-repeatable read, phantom, lost update (read-then-write), write skew | Waits, then re-checks the `WHERE` clause against the newest version and proceeds |
| Repeatable read | Per transaction (snapshot isolation) | Write skew, read-only anomalies | Waits; if the other transaction committed, raises `40001` |
| Serializable | Per transaction plus predicate tracking (SSI) | None for committed transactions | Raises `40001` on conflicts or dangerous dependency cycles |

Implications:
- Read committed re-evaluation means `UPDATE accounts SET balance = balance - 10 WHERE id = 1 AND balance >= 10` is safe as a single statement, while `SELECT balance` followed by `UPDATE ... SET balance = <computed>` is a lost-update risk.
- Repeatable read and serializable require application retry loops. Keep retried transactions free of non-idempotent side effects (send emails after commit).
- Mark long read-only reports `SET TRANSACTION ISOLATION LEVEL SERIALIZABLE, READ ONLY, DEFERRABLE` to avoid serialization failures at the cost of a possible start delay.

Retry wrapper (pseudocode in Python style):
```python
for attempt in range(5):
    try:
        with conn.transaction():           # BEGIN ISOLATION LEVEL SERIALIZABLE
            do_work(conn)
        break
    except SerializationFailure:            # SQLSTATE 40001
        sleep(backoff_with_jitter(attempt))
    except DeadlockDetected:                # SQLSTATE 40P01
        sleep(backoff_with_jitter(attempt))
else:
    raise RetriesExhausted()
```

## 3. Locks

### Table lock modes that matter for migrations
| Mode | Taken by (examples) | Blocks |
|---|---|---|
| `ACCESS SHARE` | `SELECT` | Only `ACCESS EXCLUSIVE` |
| `ROW EXCLUSIVE` | `INSERT`, `UPDATE`, `DELETE` | `SHARE` and stronger |
| `SHARE UPDATE EXCLUSIVE` | `VACUUM`, `ANALYZE`, `CREATE INDEX CONCURRENTLY`, `VALIDATE CONSTRAINT` | Itself and stronger; not reads or writes |
| `SHARE` | `CREATE INDEX` (non-concurrent) | All writes |
| `SHARE ROW EXCLUSIVE` | `CREATE TRIGGER`, adding a foreign key (both tables) | Writes |
| `ACCESS EXCLUSIVE` | Most `ALTER TABLE` forms, `DROP`, `TRUNCATE`, `VACUUM FULL`, `CLUSTER`, `REFRESH MATERIALIZED VIEW` (non-concurrent) | Everything, including `SELECT` |

The lock queue is first-come: if a long `SELECT` holds `ACCESS SHARE` and a migration requests `ACCESS EXCLUSIVE`, every subsequent query waits behind the migration. Always set `lock_timeout`.

### Row locks
- `FOR UPDATE`: exclusive for delete or key change; `FOR NO KEY UPDATE` is what ordinary updates take; `FOR SHARE` and `FOR KEY SHARE` are shared (foreign key checks use `FOR KEY SHARE`, so they do not conflict with non-key updates).
- `NOWAIT` errors immediately; `SKIP LOCKED` silently skips locked rows (queues only; never for correctness checks).

### Deadlocks
PostgreSQL detects deadlocks after `deadlock_timeout` (default 1s) and aborts one participant with `40P01`. Prevent them by acquiring locks in a consistent order:
```sql
SELECT id FROM accounts WHERE id = ANY($1) ORDER BY id FOR UPDATE;
```
Investigate with the server log (`log_lock_waits` logs waits longer than `deadlock_timeout`; it is on by default from version 19, so set it explicitly on older versions).

### Advisory locks
```sql
SELECT pg_try_advisory_xact_lock(hashtext('nightly-invoice-run'));  -- released at commit/rollback
SELECT pg_try_advisory_lock(42);  SELECT pg_advisory_unlock(42);    -- session scoped
```
Session-level advisory locks are unsafe behind transaction-mode poolers because the server session is shared; prefer transaction-scoped variants there.

## 4. Zero-downtime migration recipes

Session preamble for every step:
```sql
SET lock_timeout = '3s';
SET statement_timeout = '0';     -- or a generous bound for long validations
```
Wrap each locking step in a retry loop with backoff in the migration runner.

| Change | Safe approach |
|---|---|
| Add nullable column | `ADD COLUMN` (metadata only) |
| Add column with default | Non-volatile default is metadata only since version 11; volatile defaults (e.g. `clock_timestamp()`, `gen_random_uuid()`) rewrite the table: add without default, backfill in batches, then set default |
| Add `NOT NULL` | `ADD CONSTRAINT c CHECK (col IS NOT NULL) NOT VALID`; `VALIDATE CONSTRAINT c`; `ALTER COLUMN col SET NOT NULL` (version 12+ uses the valid check to skip the scan); `DROP CONSTRAINT c`. From version 18 you can instead `ADD CONSTRAINT c NOT NULL col NOT VALID` and then `VALIDATE CONSTRAINT c` |
| Add foreign key | `ADD CONSTRAINT fk FOREIGN KEY (...) REFERENCES ... NOT VALID`; then `VALIDATE CONSTRAINT fk` |
| Add unique constraint | `CREATE UNIQUE INDEX CONCURRENTLY u_idx ...`; `ALTER TABLE t ADD CONSTRAINT u UNIQUE USING INDEX u_idx` |
| Create index | `CREATE INDEX CONCURRENTLY` outside a transaction block; check `pg_index.indisvalid` afterwards |
| Change column type | Usually a rewrite (exceptions include widening `varchar(n)` or converting to `text`): expand/contract with a new column, dual writes or trigger, batched backfill, switch reads, drop old |
| Rename column or table | Expand/contract (new name plus compatibility view or dual columns) so old and new application versions both work |
| Drop column | Deploy code that no longer reads or writes it first; then `DROP COLUMN` (fast, space reclaimed on rewrite) |

Batched backfill:
```sql
-- repeat until 0 rows updated; commit each batch; pause between batches and watch replication lag
UPDATE orders o SET channel = 'web'
FROM (SELECT id FROM orders WHERE channel IS NULL ORDER BY id LIMIT 5000 FOR UPDATE SKIP LOCKED) b
WHERE o.id = b.id;
```

Migration tooling: many frameworks wrap migrations in a transaction; concurrent index builds must opt out of that wrapper. Keep schema migrations separate from long data backfills so deploys are not held hostage by data volume.

### Rehearsal checklist
- Run on a restored production-sized copy; record duration and locks (`SELECT * FROM pg_locks WHERE relation = 'orders'::regclass;`).
- Confirm old and new application versions both work at each intermediate state.
- Define the abort point and the rollback or forward-fix for each step.
- Schedule heavy validations off-peak and watch replication lag and WAL volume.
