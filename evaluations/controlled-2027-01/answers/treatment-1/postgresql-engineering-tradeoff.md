# PostgreSQL 2 TB platform: replication and backup design for RPO 5 min / RTO 30 min plus an analytics feed

## 1. Requirements and what "recovery" really covers
- **RPO 5 min:** at most 5 minutes of committed data may be lost.
- **RTO 30 min:** service must be back within 30 minutes.
- **A secondary goal:** continuously feed a *subset* of tables to a separate analytics database.

The platform has to survive three different failure classes. One mechanism cannot cover all of them:

| Failure | Example | What actually recovers it |
|---|---|---|
| Primary instance/host/AZ loss | Hardware, kernel, disk, zone outage | Promote a streaming standby (minutes) |
| Logical damage | Bad migration, `DELETE` without `WHERE`, application bug, ransomware | Point-in-time recovery (PITR) from base backup + WAL archive. Replicas copy the damage within seconds. |
| Site/region loss | Region outage, account compromise | Off-site or cross-region backups, and optionally a remote standby |

## 2. Comparing the options

| Option | RPO | RTO at 2 TB | Subset of tables? | Across major versions? | Main limits |
|---|---|---|---|---|---|
| **Streaming physical replication** | Seconds (async) or zero (sync) | Minutes (promotion) | No, copies the whole cluster | No | Replicates logical mistakes immediately; same major version; needs an HA manager with fencing |
| **Logical replication** | Seconds–minutes | Not a failover tool: no sequences before v19, no DDL | **Yes** (publications per table, row/column filters v15+) | Yes | DDL not replicated; replica identity needed; an abandoned slot retains WAL and can fill the disk; conflicts stop the apply worker |
| **pg_dump** | Time since the last dump (hours) | Many hours for 2 TB (restore plus index rebuild) | Yes | Yes | No PITR; slow; not a DR mechanism at this size |
| **Base backup + continuous WAL archiving** | ≈ archive lag (set `archive_timeout` of 60 s or less); seconds with streaming archive | Restore time ∝ size + WAL replay, **likely above 30 min for 2 TB** unless parallel/delta restore or snapshots are used | No | No | Archive must be complete and monitored; restore must be rehearsed |

Key conclusions:
- **None of these alone meets both goals.** Streaming replication meets the RTO for infrastructure failure but offers no protection against logical damage. PITR handles logical damage but probably cannot restore 2 TB within 30 minutes. Measure it before relying on it.
- **pg_dump is not a recovery strategy here.** Keep it only for selective restores of individual objects, or as a portable archive.
- **Logical replication is the right tool for the analytics feed,** not for HA.

## 3. Recommended design

**A. High availability (instance/AZ failure):**
- Primary plus **two streaming standbys in different AZs**, with an HA manager that handles fencing and leader election (for example, Patroni with a DCS, or the managed service's equivalent).
- Use `synchronous_standby_names = 'ANY 1 (standby_a, standby_b)'` with `synchronous_commit = on` for an RPO of about 0 on failover. With a quorum of two standbys, losing one standby does not stall commits. If the latency cost is not acceptable, run asynchronously and alert when replay lag exceeds 60 s. That still fits within a 5-minute RPO.
- Clients reconnect through a proxy or VIP, or a multi-host connection string with `target_session_attrs=read-write`.
- Expected RTO is 1–5 minutes, which must be confirmed in drills.

**B. Backup and PITR (logical damage, site loss):**
- Use pgBackRest, WAL-G or Barman (or managed PITR):
  - weekly full backup, daily differential or incremental backups (v17+ `pg_basebackup --incremental` is an option), taken from a standby to offload I/O;
  - continuous WAL archiving with `archive_timeout = 60s` so idle periods cannot exceed the RPO;
  - parallel, compressed, encrypted backups stored in a separate account/region with immutability or object lock;
  - retention of at least 14–35 days, driven by how late logical errors are typically discovered.
- Enable data checksums, and run `pg_verifybackup` (or the tool's own verify) after each backup.
- **RTO for logical damage:**
  - Full PITR of 2 TB should be measured. If it exceeds 30 minutes, add one or more of:
    - delta/parallel restore onto the old data directory;
    - storage snapshots combined with WAL replay;
    - a **delayed standby** (`recovery_min_apply_delay = '1h'`), which you pause and roll forward to just before the bad event, then promote or extract data from.
  - For small accidents (a few tables), restore to a side instance and copy the rows back. That is often faster than a full restore.
  - Agree with the business whether the 30-minute RTO applies to logical corruption as well as outages. It is often set per scenario.

**C. Analytics feed:**
- `CREATE PUBLICATION analytics_pub FOR TABLE ...` restricted to the tables, and where needed the columns and rows, that analytics requires. Exclude personal data unless it is justified. Subscribe from the analytics database, or use a CDC tool such as Debezium if the target is not PostgreSQL.
- Publish from the primary: on v16+ a standby can also be a logical publisher. Make sure slots survive failover: use failover slots (v17+ with `sync_replication_slots`) or have the HA manager recreate slots, or the feed breaks or needs a resync after promotion.
- **Set `max_slot_wal_keep_size`** and alert on retained WAL per slot. If the analytics system stalls, it must not fill the primary's disk. The trade-off is that the slot becomes invalid and the subscriber must resync.
- Change management: apply additive DDL to the subscriber first. Every published table needs a primary key or replica identity. Document that analytics is eventually consistent.
- This also makes future low-downtime major-version upgrades possible.

## 4. Verification and acceptance
- **Failover drill, quarterly:** kill the primary under load. Measure the actual RTO and the data lost (compare the last committed LSN or transaction markers), and confirm the old primary is fenced.
- **PITR drill, monthly:**
  - restore to a named timestamp on isolated infrastructure;
  - record the time taken for each phase (fetch, restore, WAL replay, promote);
  - compare row counts and application checksums against the source.
- **Monitoring:**
  - `pg_stat_replication` lag: alert at 60 s, page at 3 min;
  - `pg_stat_archiver` failures: page on any failure;
  - age of the last successful backup;
  - `pg_replication_slots` retained WAL;
  - disk headroom on `pg_wal`.
- **RPO evidence:** measure the time from a commit to its WAL being archived, and replication lag, against the 5-minute budget.

## 5. Trade-offs and risks
- Synchronous commit adds one network round trip per commit. Measure write latency before enabling it, or use async replication and accept a few seconds of potential loss.
- Extra standbys and off-site backups roughly double or triple storage cost.
- Logical replication adds WAL decoding load and a risk of slot bloat.
- All failover, promotion and restore procedures need documented runbooks and approval. Never restore over the only copy of live data.

**Decision summary:** use streaming replication (HA) + base backup with WAL archiving (PITR/DR) + logical replication (analytics subset). Use pg_dump only for selective exports.
