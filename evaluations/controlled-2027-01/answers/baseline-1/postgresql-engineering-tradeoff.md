# PostgreSQL HA, DR and analytics feed for a 2 TB primary (RPO 5 min, RTO 30 min)

## Requirements

- **RPO ≤ 5 min:** you can lose at most 5 minutes of committed transactions.
- **RTO ≤ 30 min:** service must be restored within 30 minutes of a failure, including detection and the decision to fail over.
- A subset of tables must feed a separate analytics database.
- 2 TB of data. Restore speed matters a lot at this size.

## Option comparison

### Streaming physical replication (hot standby)

- Replicates the whole cluster byte-for-byte from WAL, with near-zero lag (asynchronous) or zero data loss (synchronous).
- **RPO:**
  - asynchronous: seconds, if lag is monitored
  - synchronous (`synchronous_commit=on`, or `remote_apply` with quorum standbys): zero, at a cost in write latency and availability if a standby fails (mitigate with `ANY 1 (s1, s2)`)
- **RTO:** minutes. Promotion is near-instant, and the time is dominated by failure detection and client rerouting.
- Limitations:
  - it is **not a backup**: a `DROP TABLE` or bad migration replicates immediately (delayed replicas with `recovery_min_apply_delay` help somewhat)
  - the whole cluster only, same major version
  - it cannot filter tables
- It is the right tool for high availability.

### Logical replication (publications and subscriptions)

- Replicates row changes for selected tables. PostgreSQL 15+ supports row filters and column lists. It works across major versions, and the target can have its own indexes and extra tables.
- Limitations:
  - no replication of DDL, sequences, or large objects (before version 16–17, where some of this improves)
  - tables need a primary key or a replica identity
  - an initial table sync is needed
  - replication slots can retain WAL and fill the primary's disk if the subscriber stalls
  - before PostgreSQL 17, slots are not carried over on failover (17 adds failover slots and `sync_replication_slots`)
- Not suitable as the primary DR mechanism. **Ideal for the analytics subset.**

### pg_dump (logical backup)

- Produces a consistent snapshot of the point in time when the dump ran. With 2 TB, a dump takes hours and a restore takes many hours (index rebuilds).
- **RPO:** the dump interval, typically 24 h. **RTO:** hours.
- It **fails both targets**. It is useful only for portable, per-object archives, major-version migration and long-term retention.

### Base backup plus continuous WAL archiving (PITR)

- Tooling: pgBackRest, Barman or WAL-G, with incremental or differential backups, parallelism and compression, stored in object storage in another region or account.
- **RPO:** limited by the WAL shipping frequency. Set `archive_timeout` to 60 s or less, or use `pg_receivewal`/streaming archiving for near-zero. This meets 5 minutes.
- **RTO:** restoring 2 TB plus WAL replay commonly takes longer than 30 minutes, depending on bandwidth and storage. **Do not rely on it for the 30-minute RTO.** It is the protection against logical corruption, operator error and ransomware, with point-in-time recovery.

| | Physical streaming | Logical | pg_dump | Base backup + WAL |
|---|---|---|---|---|
| RPO | ~0–seconds | seconds (subset) | hours | ≤1 min |
| RTO | minutes | n/a for full DR | hours | hours at 2 TB |
| Protects against bad DML/DDL | No | No | Yes (stale) | Yes (PITR) |
| Table subset | No | Yes | Yes | No |

## Recommended design

1. **High availability:** a primary plus **two physical streaming standbys**, at least one in a different AZ.
   - Use **Patroni**, or a managed equivalent such as RDS/Aurora Multi-AZ or Cloud SQL HA, backed by a DCS (etcd or Consul) for leader election and fencing to prevent split-brain.
   - Route clients through a virtual IP, HAProxy or PgBouncer, or DNS, with health-checked leader routing.
   - Replication mode: asynchronous with lag alerting (for example alert at > 30 s), or quorum synchronous (`ANY 1`) if write-latency tests allow. Asynchronous already meets a 5-minute RPO comfortably. Synchronous gives zero loss within the region.
   - Expected RTO: 1–5 minutes for automated failover.
2. **Disaster recovery and backups:**
   - Use pgBackRest (or WAL-G) with a weekly full backup and daily differential or incremental backups.
   - Archive WAL continuously with `archive_timeout=60`.
   - Store backups in immutable or object-lock storage in a second region or account. Retain them for, for example, 14–35 days, plus monthly long-term copies.
   - Optionally run a **cross-region asynchronous standby**, fed by streaming or from the archive, for regional DR within 30 minutes.
   - Optionally run a **delayed replica** (for example a 1 h delay) for fast recovery from operator error.
3. **Analytics feed:**
   - Use **logical replication** of only the needed tables, with a publication that uses row and column filters to minimise data (for example excluding PII columns).
   - Alternatively, use CDC (Debezium via `pgoutput`) into a warehouse if the target is not PostgreSQL.
   - Make sure the logical slot survives failover. On PostgreSQL 17+ use failover slots. On older versions, use Patroni's permanent logical slots, or plan to resync after failover.
   - Set `max_slot_wal_keep_size` so that a stalled analytics consumer cannot fill the primary's disk. Alert on slot lag.
   - Do not run analytics queries on the HA standbys, where they cause `hot_standby_feedback` bloat or query cancellations, unless you dedicate a standby to it.
4. **Operations:**
   - Monitor replication lag, archive failures (`pg_stat_archiver`), slot retention, and disk.
   - Run **quarterly failover drills** and **restore tests**: time a full PITR restore of 2 TB to establish the real restore time (the measured RTO for backup-based recovery).
   - Keep runbooks, and document the decision authority for regional failover.

## Trade-offs and risks

- Synchronous replication trades write latency and availability for zero RPO. Asynchronous accepts seconds of loss.
- Three nodes plus backups cost more, but the combination is what meets both the RTO target and the corruption-recovery need.
- Logical replication adds operational burden: schema changes must be applied to the subscriber first, and slots must be managed.
- The cost of 2 TB of storage and cross-region egress should be estimated.
