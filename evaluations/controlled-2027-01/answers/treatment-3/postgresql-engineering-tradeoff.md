# PostgreSQL HA, backup and analytics feed: option comparison and recommendation

**Givens:** a single primary, 2 TB of data, **RPO 5 min**, **RTO 30 min**, and a subset of tables to feed a separate analytics database.
**Assumptions:** self-managed community PostgreSQL 16 or later (17 or later preferred, for failover slots), and all tables have primary keys. Before relying on any version-specific behaviour below, check it against the exact major version or the managed-service documentation.

## 1. What each mechanism actually protects against

| Mechanism | Protects against | Does **not** protect against | RPO | RTO at 2 TB |
|---|---|---|---|---|
| **Streaming physical replication** (hot standby) | Primary host or disk loss, AZ failure (if the standby is in another AZ) | Logical errors: `DROP TABLE`, bad migrations and ransomware-style deletes replicate within seconds. Also same-version only | Async: seconds (bounded by lag). Sync/quorum: ~0 | Minutes, with an HA manager doing fencing and promotion |
| **Logical replication** | Selective, cross-version data movement (analytics, upgrades) | Not an HA mechanism: no DDL, no sequences (before v19), no large objects. Conflicts stop the apply worker | n/a for DR | n/a |
| **`pg_dump`** | Selective restores, portability, long-term archival of a logical snapshot | No PITR. A 2 TB dump takes hours and a `pg_restore` with index rebuilds takes many hours | Hours to a day (time since the last dump) | Many hours: **fails 30 min** |
| **Base backup + continuous WAL archive** (pgBackRest, Barman or WAL-G) | Everything, including logical corruption, by restoring to any timestamp | Alone, restore time: copying 2 TB plus replaying WAL | ≤ `archive_timeout` (set 60 s), plus archive lag | Likely 1–3 h for 2 TB, unless using delta restore or fast storage. **Measure it** |

Two conclusions follow:
- **No single mechanism meets both objectives for all failure types.** The standby gives the 30-minute RTO for infrastructure failure. The WAL archive gives the 5-minute RPO for logical or catastrophic failure, at a longer RTO.
- **`pg_dump` has no role in DR at this size.** It is at most a supplementary logical export, for example for a few reference tables or an offline archive.

## 2. Recommended design

### 2.1 High availability (RTO 30 min, RPO 5 min for infrastructure loss)
- **Two streaming standbys** in separate AZs, each using a physical replication slot, with `hot_standby = on`.
- Durability choice:
  - **Default:** asynchronous replication plus a lag alert at 30–60 s. This easily meets the 5-minute RPO and commits never block.
  - **Stricter:** quorum sync, `synchronous_standby_names = 'ANY 1 (s1, s2)'` with `synchronous_commit = on`. Data loss is near zero, at the cost of commit latency, and commits stall if both standbys are down. Pick this only if the business wants better than 5 minutes.
- **HA manager** (Patroni or equivalent, or a managed service) performs health checks, **fences the old primary** (prevents split brain) and promotes. Clients reconnect via a VIP, a proxy, or `target_session_attrs=read-write`.
- Target failover time is 1–5 min, leaving margin within the 30-minute RTO for diagnosis and application reconnects.

### 2.2 Backup and PITR (logical errors, region loss)
- Use **pgBackRest (or equivalent)** with full backups weekly, and differential or incremental backups daily. Take backups **from a standby** to spare the primary.
- Continuous WAL archiving with **`archive_timeout = 60s`**, so a quiet primary still ships WAL within the RPO.
- Store the repository **encrypted**, with access separate from database credentials, in **another region/account**, immutable or object-locked.
- Set retention to cover the longest time-to-detect for logical errors (e.g. 14–35 days).
- Optionally add a **delayed standby** (`recovery_min_apply_delay = '1h'`). You can pause it and extract data after a bad `DELETE` in minutes, not hours, which gives a fast partial RTO for logical errors.
- Enable **data checksums**, and run `pgbackrest verify` / `pg_verifybackup` after each backup.

Be clear about RTO for a *full* restore from backup. At 2 TB it is likely above 30 minutes. Either accept this as the RTO for the "both standbys and the primary lost, or logically corrupted" scenario, or reduce it with delta restore, parallel restore, fast storage or the delayed standby. This is a decision for the business owner to sign off.

### 2.3 Analytics feed: logical replication
```sql
-- primary (wal_level = logical; restart required before v19)
CREATE PUBLICATION analytics_pub FOR TABLE orders, order_items, customers_public_v;
-- analytics DB (schema created first, with compatible definitions)
CREATE SUBSCRIPTION analytics_sub
  CONNECTION 'host=pg-primary dbname=app user=analytics_repl sslmode=verify-full'
  PUBLICATION analytics_pub WITH (failover = true);  -- v17+: slot synced to standbys
```
- **Subset and minimise:** publish only the needed tables, and use column lists and row filters (v15+) to exclude personal or sensitive columns.
- **Replica identity:** use primary keys, and avoid `REPLICA IDENTITY FULL` on large tables.
- **Failover survival:** on v17+, set `sync_replication_slots = on` and `hot_standby_feedback = on` on standbys so the logical slot moves with a failover. On older versions, plan to re-create the subscription, with a resync, after failover.
- **Slot safety:** an abandoned or stalled subscriber retains WAL and can fill the primary's disk, which is a threat to *production* availability. Set `max_slot_wal_keep_size` (e.g. 100–200 GB, sized to disk) and accept that the slot is invalidated and must be resynced if breached. Alert on retained WAL and on `pg_stat_subscription` errors.
- **Change management:** DDL is not replicated, so apply additive schema changes to the subscriber first. Sequences are not replicated before v19, which matters only if analytics needs them.
- **Initial sync:** the initial copy of the subset adds load. Run it off-peak, and tune `max_sync_workers_per_subscription`.
- Rejected alternative: feeding analytics from a physical read replica. It forces the full 2 TB, the same version, read-only access and no custom indexes or transforms, and long analytical queries conflict with replay (or bloat the primary via `hot_standby_feedback`).

## 3. Monitoring and alerts
- `pg_stat_replication` lag, with alerts at 60 s (warn) and 180 s (critical, approaching the RPO).
- `pg_replication_slots` retained WAL per slot.
- `pg_stat_archiver.failed_count` > 0, and last archived age > 2 min.
- Backup age, verify results, repository capacity.
- Subscription apply errors and lag.

## 4. Verification before declaring compliance
1. **Failover drill** (quarterly): kill the primary and measure promotion time, client recovery and lost transactions against the 30-minute / 5-minute targets.
2. **PITR drill** (monthly): restore to a named timestamp on isolated hardware, record time to restore the full 2 TB, and compare row counts and application checksums.
3. **Archive gap test:** confirm continuous WAL from the last base backup to now.
4. **Logical replication resilience:** a failover with the analytics subscription active, a DDL rollout rehearsal, and a slot-limit breach rehearsal.
5. Record the measured RTO/RPO. Only measured values count as meeting the objectives.

## 5. Risks and decisions to escalate
- Whether the full-restore RTO (> 30 min) for catastrophic or logical-loss scenarios is acceptable, or whether to invest in a delayed standby and faster restore.
- Sync vs async commit (latency vs data loss).
- Whether the analytics data contains personal data requiring minimisation or privacy review.
- Any failover or promotion in production requires the on-call DBA's authorisation.
