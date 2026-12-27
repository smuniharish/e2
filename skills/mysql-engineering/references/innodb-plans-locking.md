# InnoDB, Query Plans and Locking in MySQL

Freshness: written against the MySQL 8.4 LTS Reference Manual with notes for 8.0 and 9.x; last reviewed 2026-12. Verify version-specific items for the series you run.

## 1. InnoDB storage facts that drive design

### Clustered index
- Table rows are stored in the leaf pages of the primary key B-tree. Without an explicit primary key InnoDB uses the first `UNIQUE NOT NULL` index, or a hidden 6-byte row id, which is invisible to replication and tooling; always declare a primary key.
- Secondary index leaves store the indexed columns plus the primary key. Consequences:
  - A secondary index lookup that needs other columns does a second B-tree search on the primary key ("bookmark lookup"); covering indexes avoid it.
  - Primary key width multiplies across all secondary indexes: a `CHAR(36)` UUID key adds 36+ bytes per entry per index, versus 8 bytes for `BIGINT`.
  - Updating primary key values moves the row and rewrites every secondary entry.
- Inserts in primary key order fill pages sequentially; random keys split pages and leave them partly empty. For UUIDs, store as `BINARY(16)` and use a time-ordered variant (for example `UUID_TO_BIN(uuid, 1)` swaps time fields for MySQL's UUIDv1, or generate UUIDv7 in the application).

### Buffer pool and I/O
- Size `innodb_buffer_pool_size` to hold the hot working set; on dedicated hosts typical values are well over half of RAM, leaving room for connections and the OS. `innodb_dedicated_server=ON` sizes it automatically.
- Signals: `Innodb_buffer_pool_reads` (disk reads) relative to `Innodb_buffer_pool_read_requests`; free pages; `Innodb_buffer_pool_wait_free` above zero means page cleaning cannot keep up.
- Dump and reload of the buffer pool state at restart (`innodb_buffer_pool_dump_at_shutdown`, `innodb_buffer_pool_load_at_startup`) shortens warm-up.

### Redo, undo, purge and doublewrite
- `innodb_redo_log_capacity` (8.0.30+) replaces `innodb_log_file_size` and `innodb_log_files_in_group`. Too small a capacity forces aggressive checkpointing under heavy writes; check `Innodb_redo_log_capacity_resized` and checkpoint age metrics in `performance_schema.global_status`.
- Undo logs keep old versions for consistent reads. History list length (`SHOW ENGINE INNODB STATUS`, "History list length", or `information_schema.INNODB_METRICS` `trx_rseg_history_len`) grows while a long transaction or snapshot stays open, slowing reads that must walk version chains.
- Doublewrite: protects against torn pages. `DETECT_ONLY` writes only metadata, so it detects incomplete writes but cannot repair them.

## 2. Reading plans

### EXPLAIN formats
| Form | What it gives | Notes |
|---|---|---|
| `EXPLAIN` (traditional) | `type`, `key`, `rows`, `filtered`, `Extra` per table | Quick check of access type |
| `EXPLAIN FORMAT=TREE` | Iterator tree with estimated cost and rows | Matches execution order |
| `EXPLAIN FORMAT=JSON` | Costs, used key parts, attached conditions | Use `used_key_parts` to see how much of a composite index is used |
| `EXPLAIN ANALYZE` (8.0.18+) | Tree plus actual time, rows and loops per iterator | Executes the query; wrap DML in a rolled-back transaction or avoid |

Access types from best to worst in typical OLTP: `const`/`eq_ref` -> `ref` -> `range` -> `index` (full index scan) -> `ALL` (full table scan).

`Extra` signals: `Using index` (covering), `Using index condition` (index condition pushdown), `Using where` (filter after reading rows), `Using filesort`, `Using temporary`, `Using join buffer (hash join)`.

### EXPLAIN ANALYZE checklist
1. Find the iterator with the largest actual time (times are cumulative per loop; multiply by loops).
2. Compare estimated `rows` with actual `rows` at each join input; a 10x or larger gap points to statistics problems.
3. Check nested-loop inner sides: actual loops multiplied by per-loop rows is the real work.
4. Check whether a sort or temporary table appears for an `ORDER BY ... LIMIT` that an index could satisfy.
5. Re-run with representative parameter values, including the most common and the most selective.

### Worked example
```sql
EXPLAIN ANALYZE
SELECT o.id, o.total FROM orders o
WHERE o.customer_id = 42 AND o.status = 'open'
ORDER BY o.created_at DESC LIMIT 20;
-- -> Limit: 20 row(s) (actual time=812..812 rows=20 loops=1)
--    -> Sort: o.created_at DESC, limit input to 20 row(s) per chunk (actual time=812..812 rows=20 loops=1)
--       -> Filter: (o.`status` = 'open') (cost=... rows=310) (actual time=0.2..800 rows=52000 loops=1)
--          -> Index lookup on o using idx_customer (customer_id=42) (actual ... rows=410000 loops=1)
```
Diagnosis: the index finds 410,000 rows for a large customer, filters to 52,000, then sorts. Fix: `(customer_id, status, created_at)` lets the server read 20 entries in order without a sort. Verify the new plan shows an index lookup with no sort iterator and actual rows near 20.

## 3. Statistics and histograms
- Persistent statistics are recalculated automatically after about 10 percent of rows change (`innodb_stats_auto_recalc`); sampling depth is `innodb_stats_persistent_sample_pages` (default 20) or per table `STATS_SAMPLE_PAGES`.
- `ANALYZE TABLE t;` refreshes index statistics; it is cheap but briefly needs a flush of the table definition, so avoid during long-running queries on the table.
- Histograms describe value distribution of columns (useful for non-indexed columns in filters and join conditions):
```sql
ANALYZE TABLE orders UPDATE HISTOGRAM ON status, channel WITH 100 BUCKETS;   -- 1-1024 buckets, default 100
SELECT schema_name, table_name, column_name,
       JSON_EXTRACT(histogram, '$."histogram-type"') AS type,
       JSON_EXTRACT(histogram, '$."last-updated"') AS updated
FROM information_schema.COLUMN_STATISTICS;
ANALYZE TABLE orders DROP HISTOGRAM ON channel;
```
Histograms are not refreshed by default (`MANUAL UPDATE` is the default; `AUTO UPDATE` is available in 8.4); schedule refreshes after major data changes. The optimizer ignores a histogram on an indexed column when it can use index dives instead.

## 4. Isolation and locking

### Consistent versus locking reads under REPEATABLE READ
| Statement | Reads | Locks |
|---|---|---|
| Plain `SELECT` | Snapshot from first read in the transaction | None |
| `SELECT ... FOR SHARE` / `FOR UPDATE` | Latest committed version | Shared or exclusive next-key locks on scanned index records |
| `UPDATE` / `DELETE` with a `WHERE` | Latest committed version | Exclusive next-key locks on every index record scanned, not only those matched |
| `INSERT` | n/a | Insert-intention gap lock, then record lock |

Consequences:
- A transaction can read a value in its snapshot and then update a row whose current value differs: lost update and write skew are possible. Jepsen's analysis of MySQL 8.0.34 reported that repeatable read allowed anomalies including lost update and G-single, and that serializable is needed or explicit locks must be used.
- Updates whose `WHERE` clause is not supported by an index lock every scanned row; an unindexed `UPDATE` can effectively lock the table.
- Under `READ COMMITTED`, gap locking is largely disabled for searches and index scans (still used for foreign key and duplicate key checks), reducing contention but allowing phantoms.
- `SERIALIZABLE` turns plain `SELECT` into `FOR SHARE` reads when autocommit is off; contention and deadlocks rise.

### Lock types quick reference
| Lock | Meaning |
|---|---|
| Record lock | Lock on an index record |
| Gap lock | Lock on the gap before a record; blocks inserts into the gap; gap locks do not conflict with each other |
| Next-key lock | Record lock plus gap before it; default for locking scans under REPEATABLE READ |
| Insert-intention lock | Gap lock set by `INSERT`; compatible between inserts at different positions in the gap |
| AUTO-INC | Table-level mode controlled by `innodb_autoinc_lock_mode` (default 2, interleaved, which needs row-based binlog for safe replication) |

### Observing locks
```sql
-- who blocks whom
SELECT wait_started, locked_table, locked_index, locked_type,
       waiting_pid, waiting_query, blocking_pid, blocking_query, sql_kill_blocking_connection
FROM sys.innodb_lock_waits;

-- all locks currently held or requested
SELECT engine_transaction_id, object_name, index_name, lock_type, lock_mode, lock_status, lock_data
FROM performance_schema.data_locks;

-- long or idle transactions
SELECT trx_id, trx_started, trx_mysql_thread_id, trx_rows_locked, trx_query
FROM information_schema.INNODB_TRX ORDER BY trx_started LIMIT 10;
```
`lock_mode` values such as `X,GAP`, `X,REC_NOT_GAP` and `X,INSERT_INTENTION` show which lock type is involved.

### Deadlocks
- InnoDB detects deadlocks and rolls back the transaction with the smaller undo; the client receives error 1213 and must retry the whole transaction.
- `SHOW ENGINE INNODB STATUS\G` shows the latest deadlock under "LATEST DETECTED DEADLOCK": both transactions, the locks held ("HOLDS THE LOCK(S)") and waited for ("WAITING FOR THIS LOCK TO BE GRANTED") with index names and lock modes. Set `innodb_print_all_deadlocks=ON` to write all deadlocks to the error log.
- Common shapes and fixes:
  1. Two transactions update the same rows in different order: sort keys before updating.
  2. Concurrent `SELECT ... FOR UPDATE` on a missing key then `INSERT`: both take gap locks then both insert; use `INSERT ... ON DUPLICATE KEY UPDATE`, a unique constraint with retry, or `READ COMMITTED`.
  3. Foreign key checks take shared locks on parent rows: order parent and child writes consistently.
- Keep transactions short; never wait for user input or remote calls inside a transaction.

## 5. Diagnostics toolkit
| Need | Source |
|---|---|
| Top statements by total time | `sys.statement_analysis`, `performance_schema.events_statements_summary_by_digest` |
| Statements doing full scans | `sys.statements_with_full_table_scans` |
| Temporary tables on disk | `sys.statements_with_temp_tables` |
| Table and index I/O | `sys.schema_table_statistics`, `sys.schema_index_statistics` |
| Unused and redundant indexes | `sys.schema_unused_indexes`, `sys.schema_redundant_indexes` |
| Metadata lock waits | `sys.schema_table_lock_waits`, `performance_schema.metadata_locks` |
| Wait events per thread | `performance_schema.events_waits_summary_by_thread_by_event_name`, `sys.waits_global_by_latency` |
| Slow queries over time | Slow query log (`slow_query_log=ON`, `long_query_time`, `log_queries_not_using_indexes` with care) |
| Engine internals | `SHOW ENGINE INNODB STATUS`, `information_schema.INNODB_METRICS` |

Usage note: digest tables reset on restart and can be truncated; snapshot them before and after a change to compare.
