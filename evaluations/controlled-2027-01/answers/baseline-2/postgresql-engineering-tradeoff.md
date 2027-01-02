# PostgreSQL HA, DR and Analytics Feed: Options and Recommendation

## Requirements recap
- **RPO 5 min:** lose at most 5 minutes of committed data.
- **RTO 30 min:** service restored within 30 minutes.
- **Analytics:** feed a subset of tables to a separate database, without harming the primary.
- **Data size:** 2 TB on a single primary.

RPO and RTO come from different mechanisms. Replicas give you fast RTO. Backups with WAL archiving give you point-in-time recovery (PITR) and protection against logical corruption such as a bad migration or `DELETE` without `WHERE`. You need both.

## Option comparison

### Streaming physical replication (hot standby)
- **What it is:** a byte-for-byte WAL replay of the entire cluster to one or more standbys.
- **RPO:** seconds when asynchronous; zero with `synchronous_commit=on/remote_apply` and a synchronous standby, at the cost of commit latency.
- **RTO:** promoting the standby takes seconds. With automated failover (Patroni or similar), the total is typically under 1–2 minutes including client re-routing.
- **Limits:** it is whole-cluster only, so it can't filter tables. It needs the same major version and architecture. It replicates mistakes instantly, so it is **not a backup**. A hot standby can serve read-only queries, but long analytics queries cause replication conflicts or, with `hot_standby_feedback`, bloat on the primary.

### Logical replication (publications/subscriptions)
- **What it is:** row-level change streams per table (`CREATE PUBLICATION ... FOR TABLE ...`, with row filters and column lists from PG15 onward).
- **Strengths:** you can pick a subset of tables, the subscriber can run a different major version, and the subscriber is writable, so you can add indexes and denormalised tables for analytics.
- **Limits for DR:** no DDL replication, no sequence replication, no large objects. Every table needs a primary key or replica identity. Failover slots need careful handling (slot sync to standbys only arrived in PG17). This makes it poor as the primary DR mechanism.
- **Risks:** a stalled subscriber keeps its replication slot open, **retains WAL on the primary** and can fill the disk. Set `max_slot_wal_keep_size` and monitor slot lag. The initial table sync of large tables puts load on the primary. Schema changes must be applied to the subscriber first.

### pg_dump
- **What it is:** a logical snapshot of a single database.
- **RPO:** equal to the dump interval (hours). **RTO:** restoring 2 TB means reloading and rebuilding indexes, which typically takes **many hours**. **It can't meet a 5 min RPO or a 30 min RTO.**
- **Use:** long-term archives, per-table restores, cross-version migration, or a secondary logical backup of critical schemas.

### Base backup + continuous WAL archiving (PITR)
- **Tools:** pgBackRest, Barman or WAL-G, with parallel, compressed, incremental or differential backups sent to object storage in another region.
- **RPO:** bounded by WAL shipping. Set `archive_timeout` to 60 s, or stream WAL with `pg_receivewal` or pgBackRest async archiving, to keep RPO well under 5 min even at low write rates.
- **RTO:** restoring 2 TB from object storage with parallelism, plus WAL replay, takes roughly 1–3+ hours depending on bandwidth and WAL volume. That **usually misses a 30 min RTO** on its own. Measure it; don't assume.
- **Role:** protection against corruption and human error, and the disaster case where the primary and its replicas are all lost.

## Recommended design

1. **HA/DR: physical streaming replication with automated failover**
   - Use Patroni (with etcd/Consul) or a managed equivalent. Put the primary and **one standby in a different AZ**, plus optionally a **cross-region async standby** for regional disasters.
   - Async replication is enough for a 5 min RPO. Consider `synchronous_standby_names = 'ANY 1 (...)'` with two local standbys if you want near-zero RPO without blocking when one standby is down.
   - Route clients through a VIP, PgBouncer or HAProxy with health checks so failover is transparent. Use fencing to avoid split brain.
   - Alert when replication lag exceeds 60 s.

2. **Backups: pgBackRest (or WAL-G) with WAL archiving to immutable, versioned object storage in a second region**
   - Take a weekly full backup and daily differential/incremental backups, with continuous WAL archiving (`archive_timeout=60`).
   - Retain 14–35 days of PITR, plus periodic long-term copies.
   - Optionally keep a **delayed standby** (`recovery_min_apply_delay = '1h'`) for quick recovery from logical errors without a full restore.
   - Run a **monthly restore test** that measures actual restore time and validates data with checksums (`data_checksums`) and sample queries.

3. **Analytics: logical replication of the table subset to a separate analytics instance**
   - Publish only the required tables, with column lists to exclude PII where possible and row filters where useful.
   - Give the subscriber its own indexes and partitioning. Alternatively, use Debezium/CDC into a warehouse if the target isn't PostgreSQL.
   - Guardrails: `max_slot_wal_keep_size`, slot-lag alerts, a DDL change process (apply to the subscriber first), and a documented re-sync procedure.
   - Make sure the slot survives failover: use PG17 failover slots (`sync_replication_slots`), Patroni permanent slots, or accept a re-sync after failover.

4. **pg_dump:** only for targeted exports or a periodic logical archive of small critical schemas. Don't use it as DR.

## How the design meets the targets
| Scenario | Mechanism | Expected RPO / RTO |
|---|---|---|
| Primary node/AZ failure | Patroni failover to standby | Seconds / 1–5 min |
| Region loss | Promote cross-region standby | < 1 min / < 30 min (runbook) |
| Logical corruption / bad deploy | Delayed standby or PITR | To the chosen point / 30 min with delayed standby; hours for a full PITR |
| Analytics subscriber outage | WAL cap + re-sync | No impact on production if the cap is set |

## Trade-offs and risks
- Synchronous replication adds write latency. Async has a non-zero RPO, but it fits within 5 min.
- Logical slots can endanger the primary's disk. The cap can invalidate a slot, forcing a re-sync; that trade-off is acceptable.
- Running standbys costs roughly 2–3× the infrastructure. This is the price of the 30 min RTO.
- Failover must be **drilled** quarterly. Untested runbooks don't meet an RTO.

## Next steps
Measure WAL generation rate, restore throughput and failover time in staging; document the runbooks; set up monitoring for lag, archive failures, slot retention and backup age.
