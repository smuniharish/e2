# Operations, Replication and Backup in PostgreSQL

Freshness: verify against current PostgreSQL and tool documentation (pooler, backup tool, managed service); last reviewed 2026-12.

## 1. Connections and pooling
Each PostgreSQL connection is a server process with its own memory. Thousands of mostly idle connections waste memory and increase snapshot and lock-table overhead; throughput usually peaks when active connections are a small multiple of CPU cores.

| Pooler mode (PgBouncer terms) | Server connection held for | Breaks |
|---|---|---|
| Session | Whole client session | Nothing, but little multiplexing |
| Transaction | One transaction | Session `SET`, session advisory locks, `LISTEN`, temp tables across transactions, `WITH HOLD` cursors; protocol-level prepared statements work only when the pooler supports them (PgBouncer 1.21+ with `max_prepared_statements` > 0) |
| Statement | One statement | Multi-statement transactions |

Practices:
- Size the server-side pool from measured concurrency, not client count; set `max_connections` with headroom for admin and replication.
- Use `SET LOCAL` inside transactions instead of session `SET` when pooling in transaction mode.
- Set client connect timeouts and pool acquisition timeouts so overload fails fast rather than queueing indefinitely.

Saturation check:
```sql
SELECT state, count(*) FROM pg_stat_activity
WHERE backend_type = 'client backend' GROUP BY state;
SHOW max_connections;
```

## 2. Declarative partitioning
```sql
CREATE TABLE measurements (
  device_id   bigint      NOT NULL,
  recorded_at timestamptz NOT NULL,
  value       double precision,
  PRIMARY KEY (device_id, recorded_at)          -- must include the partition key
) PARTITION BY RANGE (recorded_at);

CREATE TABLE measurements_2026_12 PARTITION OF measurements
  FOR VALUES FROM ('2026-12-01') TO ('2027-01-01');

CREATE INDEX ON measurements (device_id, recorded_at DESC);  -- propagates to partitions
```
- Choose range (time), list (region, tenant tier) or hash (even spread when no natural range) from the dominant filter and retention policy.
- Retention: `ALTER TABLE measurements DETACH PARTITION measurements_2025_01 CONCURRENTLY;` (version 14+, outside a transaction block, and not allowed while the parent has a `DEFAULT` partition) then `DROP TABLE`. If it is interrupted, finish with `DETACH PARTITION ... FINALIZE`. This avoids massive `DELETE` and the resulting vacuum load.
- Attaching a pre-loaded table: add a matching `CHECK` constraint first so `ATTACH PARTITION` can skip the validation scan.
- Prefer no default partition: inserts outside every range then fail loudly instead of hiding missing partitions, and online detach stays available. If you need one (`CREATE TABLE measurements_default PARTITION OF measurements DEFAULT;`), keep it near-empty, because adding a partition scans it and plain `DETACH` takes an `ACCESS EXCLUSIVE` lock on the parent.
- Create future partitions ahead of time (scheduled job or an extension such as `pg_partman` where available) and alert when fewer than N future partitions exist.
- Verify pruning: `EXPLAIN` should show only the relevant partitions, or `Subplans Removed` for run-time pruning.

## 3. Replication

### Physical streaming replication
- Byte-for-byte copy of the cluster via WAL; standbys are read-only (`hot_standby`), same major version.
- A standby is configured with `primary_conninfo`, an optional `primary_slot_name`, and a `standby.signal` file (version 12+).
- Durability spectrum via `synchronous_commit`: `off` (may lose recent commits on crash, never corrupts), `local`, `remote_write`, `on` (flushed on synchronous standby), `remote_apply` (visible on standby, enables read-your-writes on that standby).
- Quorum synchronous replication: `synchronous_standby_names = 'ANY 1 (standby_a, standby_b)'`. With synchronous replication and no available standby, commits wait; plan for that availability trade-off.
- Version 19 adds a `WAIT` command that lets a session on a standby wait until a given LSN is replayed, giving per-request read-your-writes without making every commit use `remote_apply`.

Lag monitoring on the primary:
```sql
SELECT application_name, state, sync_state, write_lag, flush_lag, replay_lag,
       pg_size_pretty(pg_wal_lsn_diff(pg_current_wal_lsn(), replay_lsn)) AS replay_gap
FROM pg_stat_replication;
```
On a standby: `SELECT now() - pg_last_xact_replay_timestamp() AS replay_delay;` (misleading when the primary is idle).

Failover: use a proven high-availability manager or managed service rather than scripts; it must fence the old primary to prevent split brain, and clients must reconnect to the new primary (DNS, virtual IP, proxy or multi-host connection strings with `target_session_attrs=read-write`). Rehearse failover and measure actual RTO and data loss.

### Logical replication
- Row-level change streams per table via publications and subscriptions; works across major versions, enabling low-downtime upgrades and selective replication.
```sql
-- publisher (wal_level = logical; from version 19 logical replication can also be enabled on a wal_level = replica server without a restart)
CREATE PUBLICATION orders_pub FOR TABLE orders, order_items;
-- subscriber (tables must already exist with compatible definitions)
CREATE SUBSCRIPTION orders_sub
  CONNECTION 'host=pub.example.internal dbname=shop user=replicator'
  PUBLICATION orders_pub;
```
- Limitations to plan for: DDL is not replicated (apply schema changes to subscribers first for additive changes); sequence values are not replicated before version 19 (19 adds `FOR ALL SEQUENCES` publications and `ALTER SUBSCRIPTION ... REFRESH SEQUENCES`; on older versions reset sequences on the subscriber before cut-over); `UPDATE`/`DELETE` need a replica identity (primary key, or `REPLICA IDENTITY FULL` at higher cost); conflicts stop the apply worker until resolved.
- Logical decoding slots power CDC tools; an abandoned slot retains WAL indefinitely and can fill the disk. Alert on retained WAL and set `max_slot_wal_keep_size` where acceptable.

## 4. Backup and point-in-time recovery

| Method | What you get | Limits |
|---|---|---|
| `pg_dump -Fc` / `pg_restore -j N` | Logical, consistent snapshot of one database; portable across versions; selective restore | Slow for large databases; no PITR; roles and tablespaces need `pg_dumpall --globals-only` |
| Base backup (`pg_basebackup` or a backup tool) plus continuous WAL archive | Physical copy plus every change since; restore to any point in the archive window | Same major version; archive must be complete and monitored |
| Storage or managed snapshots | Fast whole-volume copies | Crash-consistent only unless coordinated; verify provider PITR semantics |

Dedicated tools (for example pgBackRest, Barman, WAL-G) add compression, parallelism, retention, encryption and verification; prefer them to hand-written `archive_command` scripts.

PITR procedure outline (self-managed):
1. Stop or isolate the target; never restore over the only copy of live data.
2. Restore the most recent base backup taken before the target time into an empty data directory.
3. Configure `restore_command` to fetch archived WAL, and `recovery_target_time = '2026-12-19 14:03:00+00'` (or `recovery_target_lsn`/`recovery_target_xid`), plus `recovery_target_action = 'pause'` to inspect before promoting.
4. Create `recovery.signal` (version 12+) and start the server; inspect data at the paused point.
5. Promote (`SELECT pg_promote();`), then repoint or extract data as planned.

Verification:
- Use `pg_verifybackup` (version 13+) or the backup tool's verify command after each backup.
- Monitor archiving: `SELECT archived_count, failed_count, last_failed_wal, last_failed_time FROM pg_stat_archiver;`
- Run scheduled restore drills that measure time to restore and compare row counts and application-level checksums against the source; an unrestored backup is unproven.
- Enable data checksums to detect storage corruption: `initdb` enables them by default from version 18; older clusters need `initdb --data-checksums` or an offline `pg_checksums --enable`. `pg_upgrade` requires both clusters to match.
- Encrypt backups, restrict access separately from the database, and keep at least one copy isolated from the production account or region.

## 5. Monitoring essentials
| Signal | Query or view | Alert idea |
|---|---|---|
| Top query cost | `pg_stat_statements` | Regression in `mean_exec_time` for top queries |
| Waits and blockers | `pg_stat_activity`, `pg_blocking_pids()`, `pg_locks` | Sessions waiting on locks longer than N seconds |
| Idle in transaction | `pg_stat_activity WHERE state = 'idle in transaction'` | Any older than the timeout |
| Cache efficiency | `pg_stat_database.blks_hit / (blks_hit + blks_read)` | Sudden drop from baseline |
| Temp spills | `pg_stat_database.temp_files`, `temp_bytes` | Growth trend |
| Deadlocks | `pg_stat_database.deadlocks` | Non-zero rate |
| Checkpoints | `pg_stat_checkpointer` (version 17+) or `pg_stat_bgwriter` | Requested checkpoints dominating timed ones (raise `max_wal_size`) |
| Vacuum and XID age | `pg_stat_user_tables`, `age(datfrozenxid)` | Thresholds from the MVCC reference |
| Replication | `pg_stat_replication`, `pg_replication_slots` | Lag and retained WAL thresholds |
| Archiving | `pg_stat_archiver` | Any failures |

Record baselines before changes so regressions are detectable.
