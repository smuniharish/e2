# Online DDL, Replication and Backup in MySQL

Freshness: written against the MySQL 8.4 LTS Reference Manual with notes for 8.0 and 9.x; last reviewed 2026-12. Oracle's end-of-life notice states MySQL 8.0 entered Sustaining Support on 21 April 2026 and recommends 8.4 LTS or 9.7 LTS.

## 1. Online DDL

### Algorithm selection
| Clause | Behaviour | Concurrency |
|---|---|---|
| `ALGORITHM=INSTANT` (default in 8.4 when supported) | Metadata-only change | DML continues; only a brief exclusive metadata lock |
| `ALGORITHM=INPLACE, LOCK=NONE` | Rebuilds or builds structures inside InnoDB, logging concurrent DML | DML continues; exclusive metadata lock briefly at start and end |
| `ALGORITHM=INPLACE, LOCK=SHARED` | As above but blocks writes | Reads only |
| `ALGORITHM=COPY` | Creates a new table and copies rows | Writes blocked for the duration |

Always write the strongest acceptable clause explicitly. If the server cannot honour it, the statement fails immediately rather than falling back to a slower algorithm.

INSTANT limits to check (8.4):
- Not supported for tables using `ROW_FORMAT=COMPRESSED`, tables with a `FULLTEXT` index, or temporary tables.
- Each instant add or drop creates a row version; the maximum is 64 (255 from 9.1.0). Check headroom with `SELECT name, total_row_versions FROM information_schema.INNODB_TABLES WHERE name = 'app/orders';`. A table rebuild (for example `ALTER TABLE ... FORCE`, `OPTIMIZE TABLE`) resets the count.
- Columns added instantly cannot be combined in one statement with operations that do not support INSTANT.

### Metadata lock pitfalls
Any DDL, including INSTANT, needs an exclusive metadata lock at least briefly. Sequence of a typical outage:
1. A long transaction (or an idle session that ran a `SELECT` inside an open transaction) holds a shared MDL on `orders`.
2. `ALTER TABLE orders ...` queues for the exclusive MDL.
3. Every new query on `orders` queues behind the DDL; connection pools fill; the application stalls.

Mitigation:
```sql
SET SESSION lock_wait_timeout = 3;   -- DDL gives up quickly instead of blocking everyone
-- before running: check for blockers
SELECT object_schema, object_name, waiting_pid, waiting_query, blocking_pid, blocking_account,
       sql_kill_blocking_connection
FROM sys.schema_table_lock_waits;
SELECT trx_mysql_thread_id, trx_started, trx_state, trx_query
FROM information_schema.INNODB_TRX WHERE trx_started < NOW() - INTERVAL 60 SECOND;
```
Retry with exponential backoff in the migration tool; set application-side transaction timeouts so idle-in-transaction sessions do not persist.

### Large-table changes and external tools
For changes that require `COPY` (for example column type changes) or where replica apply time of an in-place rebuild is unacceptable:
| Tool | Mechanism | Considerations |
|---|---|---|
| gh-ost (github/gh-ost) | Creates a ghost table, copies rows in chunks and applies changes read from the binary log; triggerless | Requires row-based binlog accessible to the tool; throttles on replica lag; controlled cut-over; foreign keys are limited |
| pt-online-schema-change (Percona Toolkit) | Creates a new table, copies in chunks, keeps it in sync with triggers | Triggers add write overhead; foreign key handling options need care; throttles on load and lag |
| Expand/contract in the application | Add new column, dual-write, backfill in batches, switch reads, drop old column | Most control; longer; needs application releases |

All approaches need: disk space for a full copy, a rehearsal on production-sized data, throttling thresholds, a cut-over window, and a back-out plan (keep the old table until verified).

### Batched backfill pattern
```sql
-- repeat until 0 rows affected; pause between batches when replica lag exceeds threshold
UPDATE orders SET channel = 'web'
WHERE id > @last_id AND id <= @last_id + 5000 AND channel IS NULL;
-- advance @last_id by 5000; record progress outside the table
```

## 2. Replication

### Binary log and GTIDs
- Binary logging is enabled by default in 8.0 and later. Row-based format is the default; `binlog_format` is deprecated, so treat row-based logging as the only target. Use `binlog_row_image=FULL` unless downstream consumers are known to cope with `MINIMAL`.
- GTIDs identify each transaction uniquely (`source_uuid:sequence`), making failover and replica repointing safe: `gtid_mode=ON`, `enforce_gtid_consistency=ON`, `CHANGE REPLICATION SOURCE TO ... SOURCE_AUTO_POSITION=1`.
- Use `SHOW BINARY LOG STATUS` (8.4; `SHOW MASTER STATUS` was removed) and `SHOW REPLICA STATUS`.
- Crash-safe replicas: replication metadata in tables (default) and `relay_log_recovery=ON`.
- Multi-threaded applier: `replica_parallel_workers` (default 4 in 8.0.27+) with `replica_preserve_commit_order=ON`; large single transactions still apply serially.

### Durability options
| Option | Acknowledged commit survives source loss? | Cost |
|---|---|---|
| Asynchronous | No; recent transactions can be lost on failover | Lowest latency |
| Semisynchronous (`rpl_semi_sync_source` / `rpl_semi_sync_replica` plugins) | Yes while at least `rpl_semi_sync_source_wait_for_replica_count` replicas acknowledge; falls back to async on timeout (`rpl_semi_sync_source_timeout`) | One network round trip per commit; with `rpl_semi_sync_source_wait_point=AFTER_SYNC` (default) other clients do not see the commit until acknowledged |
| Group Replication / InnoDB Cluster | Yes, consensus among a majority of members | Higher commit latency, write conflicts certified, size and transaction limits; managed with MySQL Shell AdminAPI and MySQL Router |

Monitor semisynchronous fallback (`Rpl_semi_sync_source_status`, `Rpl_semi_sync_source_no_tx`) and alert, because a silent fallback changes the RPO.

### Replica lag diagnosis
```sql
SHOW REPLICA STATUS\G     -- Replica_IO_Running, Replica_SQL_Running, Seconds_Behind_Source, Last_Error
SELECT * FROM performance_schema.replication_applier_status_by_worker\G
SELECT * FROM performance_schema.replication_connection_status\G
```
Causes in order of frequency: large transactions (batch them), tables without primary keys under row-based replication (every row event scans the table), DDL applied serially, under-provisioned replica I/O, long queries on the replica holding locks.

### Failover
- Use tooling that fences the old source (for example InnoDB Cluster with MySQL Router, Orchestrator-style managers or managed service failover) and repoints replicas by GTID.
- Set `super_read_only=ON` on replicas to prevent accidental writes.
- Measure data loss in rehearsals: compare `gtid_executed` sets between old source and promoted replica.

## 3. Backup and point-in-time recovery
| Method | Type | Strengths | Limits |
|---|---|---|---|
| `mysqldump --single-transaction --routines --events --triggers` | Logical | Simple, portable | Slow to restore large data; consistent only for InnoDB |
| MySQL Shell `util.dumpInstance()` / `util.loadDump()` | Logical, parallel | Faster parallel dump and load, chunked | Requires MySQL Shell |
| MySQL Enterprise Backup | Physical, hot | Fast for large data, incremental | Enterprise licence |
| Percona XtraBackup | Physical, hot | Open source, incremental | Version compatibility with server releases must match |
| Clone plugin | Physical copy to another instance | Fast replica provisioning | Not a retained backup by itself |
| Storage or cloud snapshots | Block level | Fast | Must be crash-consistent with redo and binlog on the same snapshot set |

PITR procedure outline:
1. Restore the latest full backup taken before the target time to an isolated instance.
2. Identify the binlog position or GTID set at backup completion (recorded by the backup tool).
3. Replay binlogs up to just before the bad event:
```bash
mysqlbinlog --start-position=<pos> --stop-datetime="2026-12-01 10:14:59" binlog.000412 binlog.000413 \
  | mysql --host=restore-host -u restore_admin -p
```
   With GTIDs prefer `--exclude-gtids` / `--include-gtids` or `--stop-position` on the event found with `mysqlbinlog --verbose`.
4. Validate row counts, checksums (`CHECKSUM TABLE` or application checks) and constraints, then promote or extract the data.

Retain binlogs at least as long as the oldest backup you would restore from (`binlog_expire_logs_seconds`) and archive them off-host.

## 4. Character sets and SQL mode
- Server default character set is `utf8mb4` with collation `utf8mb4_0900_ai_ci` (accent- and case-insensitive). Use `utf8mb4_0900_as_cs` or `utf8mb4_bin` where case-sensitive uniqueness is needed. `utf8` currently means `utf8mb3`, which cannot store 4-byte characters such as emoji.
- Mixing collations across joined columns causes conversions that prevent index use or raise "Illegal mix of collations"; standardise.
- Converting a table: `ALTER TABLE t CONVERT TO CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci;` rebuilds the table (COPY); index prefix limits are in bytes (3072 for DYNAMIC rows), so long `VARCHAR` indexes may need adjusting.
- Default `sql_mode` in 8.x includes `ONLY_FULL_GROUP_BY`, `STRICT_TRANS_TABLES`, `NO_ZERO_IN_DATE`, `NO_ZERO_DATE`, `ERROR_FOR_DIVISION_BY_ZERO` and `NO_ENGINE_SUBSTITUTION`. Check `SELECT @@GLOBAL.sql_mode, @@SESSION.sql_mode;` and audit ORMs or connection strings that override it.

## 5. Security
- Authentication: `caching_sha2_password` is the default; `mysql_native_password` was deprecated in 8.0.34, is disabled by default in 8.4 and removed in 9.0.0. Migrate accounts before upgrading: `ALTER USER 'app'@'%' IDENTIFIED WITH caching_sha2_password BY '...';` (supply the secret from a secrets manager, not in scripts).
- Require TLS: `require_secure_transport=ON`; per account `REQUIRE SSL` or `REQUIRE X509`.
- Privileges: grant on specific schemas; roles for groups of privileges; avoid `ALL PRIVILEGES ON *.*` and `SUPER` for applications; review with `SHOW GRANTS FOR ...`; `partial_revokes` can restrict schema access within global grants.
- Encryption at rest: InnoDB tablespace, redo and undo encryption with a keyring component; binlog encryption with `binlog_encryption=ON`.
- Restrict `LOAD DATA LOCAL` (`local_infile=OFF` unless needed) and `secure_file_priv`.
- Auditing: MySQL Enterprise Audit or comparable plugins for privileged activity.

## 6. Upgrades
1. Read release notes for each series crossed; upgrades must not skip an LTS series (for example 8.0 -> 8.4 -> 9.7).
2. Run `util.checkForServerUpgrade()` in MySQL Shell against the source.
3. Check removed or changed items: authentication plugins, `SHOW MASTER STATUS` and similar terminology changes, deprecated variables, reserved words, default changes.
4. Upgrade a replica first, run production read traffic or replayed workload against it, compare plans for top statements.
5. Switch over, keep the old version replica for rollback by replication where supported (downgrade within a series is limited; plan for forward fixes).
