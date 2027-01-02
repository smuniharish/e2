# PostgreSQL resilience and analytics feed: design recommendation

## Requirements restated
- **RPO ≤ 5 min.** No more than five minutes of committed writes may be lost, whether the cause is losing the primary **or** a logical disaster (bad migration, accidental `DELETE`, ransomware).
- **RTO ≤ 30 min.** Service must be back on a writable primary within 30 minutes.
- **Analytics feed.** A subset of tables must go to a separate analytics database without loading or endangering the OLTP primary.
- **Constraint.** 2 TB on one primary. Any approach that needs a full copy or restore during an incident will be slow.

No single mechanism meets all three. The design below combines three, each covering what the others cannot.

## Option comparison
| Mechanism | Protects against | RPO | RTO at 2 TB | Weaknesses |
|---|---|---|---|---|
| **Streaming physical replication** (hot standby) | Primary host, disk or AZ loss | Seconds (async) or zero (sync) | Minutes (promote + reconnect) | Replicates logical mistakes immediately; same major version; not selective |
| **Logical replication** | Nothing for DR on its own; moves selected tables | n/a for DR | n/a | No DDL replication; sequences not replicated before v19; needs replica identity; slots can retain WAL and fill the disk; apply conflicts stop replication |
| **`pg_dump`** | Logical loss, if the dump predates it | Equals dump interval (daily → 24 h) | Many hours for 2 TB (restore + index builds) | No PITR; long runtime holds an old snapshot (vacuum/xmin pressure); fails both targets |
| **Base backup + continuous WAL archiving** | Logical corruption, deletes, ransomware (isolated copy), total site loss | ~1 min with `archive_timeout = 60s` | Restore of 2 TB + WAL replay, typically **over an hour** unless using snapshot/delta restore | Archive gaps break PITR; must be monitored and drilled |

What follows from the table:
- **RTO 30 min for host failure needs a hot standby.** Restoring 2 TB from backup will not reliably finish in 30 minutes. At about 500 MB/s that is roughly 70 minutes before WAL replay starts, so backup restore is the path for logical disasters, not for routine failover.
- **RPO 5 min for logical disasters needs PITR.** A standby has already applied the bad `DELETE`. Only WAL archiving lets you restore to 14:02:59.
- **`pg_dump` is not the DR mechanism.** Keep it only for small, selective exports (for example a schema-only dump or one reference table) and for major-version moves where useful.
- **Logical replication is the right tool for the analytics subset, not for DR.**

## Recommended design

### 1. High availability: streaming replication
- Run **two hot standbys**, in separate AZs, each with its own physical replication slot, plus `max_slot_wal_keep_size` so a dead standby cannot fill the primary's disk.
- Replicate **asynchronously** by default, and alert when replay lag exceeds 30 seconds and when retained WAL exceeds a set size. Steady-state data loss on failover is then seconds, well inside 5 minutes. If the business later wants zero loss, use `synchronous_standby_names = 'ANY 1 (standby_a, standby_b)'`. That adds commit latency, and writes stall if both standbys are down, so decide deliberately.
- Let a **proven HA manager or managed service** handle failover (fencing the old primary, promotion, DNS/VIP or proxy update). Clients use multi-host connection strings with `target_session_attrs=read-write` and short connect timeouts.
- The standbys can also serve lag-tolerant reads, but keep read-your-writes paths on the primary.

### 2. Backup and PITR
- Use a dedicated tool (pgBackRest, Barman or WAL-G) rather than a hand-written `archive_command`. Take a **weekly full + daily differential/incremental** base backup from a standby to spare primary I/O, with parallel compression and encryption.
- Set **`archive_timeout = 60s`** so a quiet period cannot leave more than about a minute of WAL unarchived. Archiving runs asynchronously, so the PITR RPO is then about 1-2 minutes.
- Store the archive in object storage in another region/account, with immutability or object lock. Keep it separate from production credentials so it protects against ransomware.
- Retention example: 14-35 days of PITR, plus monthly backups kept according to policy.
- For faster logical-disaster recovery, a **delayed standby** (`recovery_min_apply_delay = '1h'`) can be paused and promoted to a point just before an error. That recovers in minutes instead of a full restore. It is optional, but valuable at this size.
- Enable data checksums and run `pg_verifybackup` or the tool's verify command after each backup.

### 3. Analytics feed: logical replication
```sql
-- primary (wal_level = logical; requires restart before v19)
CREATE PUBLICATION analytics_pub FOR TABLE orders, order_items, customers_public;
-- optional row/column filters (v15+) to exclude PII columns or tenants
-- analytics DB: create compatible tables first, then
CREATE SUBSCRIPTION analytics_sub CONNECTION 'host=... user=analytics_repl sslmode=verify-full'
  PUBLICATION analytics_pub;
```
- Give each published table a primary key, or accept `REPLICA IDENTITY FULL` cost.
- Use **column lists** to keep personal data out of analytics unless there is a documented purpose.
- **Slots are the main risk.** If analytics is down, the primary keeps WAL. Set `max_slot_wal_keep_size`, alert on `pg_replication_slots` retained WAL, and have a runbook to drop and resync.
- **Failover.** Logical slots must survive promotion or the feed breaks. On v17+, use failover-enabled slots synchronised to the standby. On older versions, plan a resync after failover. Check the behaviour against your exact version and service.
- **Schema changes.** Apply additive DDL to the subscriber first, then the publisher, and put this into the migration checklist.
- The initial copy of large tables adds load, so schedule it off-peak. If analytics needs history or transformations beyond table replication, a CDC pipeline reading the same slot is the alternative.

## Verification and operations
- **Failover drill** each quarter: promote a standby under load and measure actual RTO and data loss (target < 5 min for the RTO portion, zero to seconds for data loss).
- **PITR drill** each month: restore to a named timestamp on isolated infrastructure. Record restore time, compare row counts and application checksums, and confirm the archive has no gaps (`pg_stat_archiver.failed_count = 0`).
- **Alerts:** replication lag, slot-retained WAL, archive failures, backup age older than 26 hours, analytics subscription state, and disk headroom.
- Prove restore speed at 2 TB. If a restore exceeds the agreed logical-disaster RTO, add the delayed standby or storage-snapshot restores.

## Trade-offs and decisions needed
- Async versus sync replication trades commit latency and write availability against zero data loss.
- Two standbys plus an analytics DB plus off-site backups roughly triples storage cost. That is the price of meeting RTO 30 minutes at this size.
- The business should confirm whether the 30-minute RTO also applies to logical corruption. If it does, the delayed standby becomes mandatory.
- Get DBA/SRE sign-off before enabling `wal_level = logical` (restart) and before the first production failover test.
