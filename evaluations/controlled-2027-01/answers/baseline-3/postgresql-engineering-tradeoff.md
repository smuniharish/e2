# PostgreSQL HA, DR and analytics feed: option comparison and recommendation

## Requirements restated
- 2 TB single primary; **RPO ≤ 5 min**, **RTO ≤ 30 min**.
- Feed a subset of tables to a separate analytics database without loading the primary.
- Implicit requirements: protection against both **node loss** and **logical corruption** (bad deploy, `DELETE` without `WHERE`), plus tested restores.

## Options compared

### Streaming physical replication (hot standby)
- Ships WAL byte-for-byte to a replica of the whole cluster. Async lag is typically sub-second. Sync replication can give RPO = 0 at a write-latency cost.
- **RTO**: promotion takes seconds to a minute. With Patroni or a similar failover manager, plus a VIP or DNS change, the total is a few minutes.
- **Limits**: the whole cluster only (no table subset), same major version, same architecture. It replicates mistakes instantly, so it is **not a backup**. Long queries on the standby conflict with replay (`hot_standby_feedback` trades this for bloat on the primary).
- **Fit**: this is the primary mechanism for RTO and RPO on node or AZ failure.

### Logical replication (publications/subscriptions)
- Decodes WAL into row changes for **selected tables**. It works across major versions and into a subscriber with different indexes or extra tables.
- **Limits**: no DDL replication (schema changes must be applied manually or with tooling, subscriber first); sequences are not replicated (before PG 16/17 capabilities); tables need a primary key or replica identity; large objects are not supported. Initial sync of big tables takes time. A slow or dead subscriber keeps a **replication slot** that retains WAL and can fill the primary's disk. Logical slots do not follow failover before PG 17 (`failover` slots / `sync_replication_slots`), so after promotion the analytics feed must be re-created or resynced unless you are on PG 17+.
- **Fit**: the right tool for the analytics subset. It is unsuitable as the HA mechanism.

### pg_dump (logical backup)
- Portable, selective and version-independent. Good for migrations, a single table restore and long-term archives.
- **At 2 TB**: dumps take hours, and restores (including index builds) can take many hours. The RPO equals the dump interval (typically 24 h). **It cannot meet RPO 5 min or RTO 30 min.** It also adds load and long-running snapshots (which hold back vacuum).
- **Fit**: a supplementary logical export only.

### Base backup + continuous WAL archiving (PITR)
- Physical base backup (pg_basebackup, or better **pgBackRest** / WAL-G / Barman with parallelism, compression, incremental/differential backups, checksum verification and encryption) plus archived WAL. `archive_timeout` bounds the RPO on quiet systems, and `archive-async` keeps up with bursts.
- **RPO**: minutes or better. It can recover to just before a logical error (point-in-time).
- **RTO**: restoring 2 TB plus replaying WAL can take 1 to several hours, depending on throughput. This is usually **above 30 min**, so it is a DR and corruption tool, not the primary failover path. Delta restore and frequent incrementals help.
- **Fit**: mandatory for corruption recovery and site loss. It also seeds replicas.

| | RPO | RTO | Subset | Protects vs logical error | Primary load |
|---|---|---|---|---|---|
| Physical streaming | ~0–seconds | minutes | No | No | Low |
| Logical replication | seconds | n/a (not HA) | Yes | No | Moderate (decoding, slots) |
| pg_dump | hours–day | hours | Yes | Yes (coarse) | High during dump |
| Base backup + WAL | ≤ archive interval | ~hours at 2 TB | No | Yes (PITR) | Low |

## Recommended design
1. **HA**: primary plus **two streaming standbys** in different AZs, managed by **Patroni** (with etcd/Consul) or a managed equivalent. Use async replication, or `synchronous_standby_names = 'ANY 1 (...)'` if the write latency is acceptable. Enable `pg_rewind` and fencing to avoid split-brain. Connections go through HAProxy/pgBouncer or DNS with short TTLs. Expected RTO is 1–5 min, and RPO is seconds (0 with quorum sync).
2. **Backups**: **pgBackRest** to object storage in another region. Take a weekly full backup and a daily differential/incremental, use continuous async WAL archiving with `archive_timeout = 60s`, encrypt, and apply retention (for example 14–35 days) with immutability/object lock against ransomware. Optionally keep a cross-region standby fed from the WAL archive for regional DR.
3. **Logical-error protection**: PITR from pgBackRest. Optionally add a **delayed standby** (`recovery_min_apply_delay = 1h`) for a faster rewind than a full restore.
4. **Analytics feed**: a **logical replication publication** for the selected tables, subscribed by the analytics Postgres. Or use **Debezium/CDC** into a warehouse if the target is not Postgres. Publish from the primary (or from a standby on PG 16+, which supports logical decoding on standbys and reduces load on the primary). Controls:
   - `max_slot_wal_keep_size` to cap WAL retention, plus alerts on slot lag and on inactive slots.
   - On PG 17+, use failover-enabled slots so the feed survives promotion. Otherwise add a runbook step to re-create the slot and resync after failover.
   - Give every table a primary key or replica identity, and make DDL changes part of the migration process (apply to the subscriber first).
   - Use a dedicated replication role with least privilege, and keep the columns published only to those needed (column lists are supported on PG 15+). Mask PII if analytics does not need it.
5. **pg_dump**: keep it only for periodic schema dumps and specific exports, not for recovery.

## Verification
- **Monthly restore test** from backups to a scratch instance, with the restore time measured against RTO and data verified (row counts, checksums, app smoke tests). Automate this.
- **Quarterly failover drills** (planned switchover and an unplanned kill) that measure the real RTO and data loss.
- Monitoring for replication lag (bytes and seconds), archive failures (`pg_stat_archiver`), slot retained WAL, disk headroom and backup age. Alert well before the 5-minute RPO is at risk.
- Document runbooks for failover, PITR, re-seeding a standby and rebuilding the logical subscriber.

## Trade-offs and open questions
- Sync replication gives RPO 0 but adds commit latency and availability coupling. With ANY-1 of 2 the risk is reduced.
- Logical decoding adds CPU and WAL volume on the source. At very high write rates, consider CDC from a standby.
- A managed service (RDS/Aurora, Cloud SQL, Azure Flexible Server) provides most of this with less effort. Check its RTO guarantees and logical replication support.
- Confirm the PostgreSQL version, write rate, WAL volume per day and network bandwidth. These determine restore time and whether incremental backups are sufficient.
