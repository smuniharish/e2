# Data services selection (Google Cloud)

Freshness: verify against current Google Cloud documentation; last reviewed 2026-12. Limits quoted here were checked against product quota pages in 2026-12; editions, SLAs and regional availability change. Engine internals belong to `postgresql-engineering`; key and partition modelling for wide-column stores to `partitioned-nosql-engineering`.

## 1. Selection procedure
1. Write down the dominant access patterns with rates: point reads, range scans, joins, secondary lookups, aggregations, writes per second per entity, and the largest object or row.
2. State the consistency requirement per operation (read-your-writes, cross-entity transactions, global strong consistency, tolerable staleness).
3. State RTO, RPO, residency and the failure scope that must be survived (zone, region).
4. Shortlist with the table below; reject options whose hard limits (item size, per-key write rate, transaction scope) the workload would hit at forecast peak.
5. Prototype the two or three critical access paths at realistic scale before committing; measure p99 latency and cost per million operations.
6. Record the decision with rejected alternatives and the limits the design depends on.

| Requirement | Cloud SQL | AlloyDB | Spanner | Firestore | Bigtable |
|---|---|---|---|---|---|
| Data model | Relational (PostgreSQL, MySQL, SQL Server) | Relational (PostgreSQL-compatible) | Relational (GoogleSQL or PostgreSQL dialect) | Document | Wide-column by row key |
| Write scaling | Vertical, one primary | Vertical primary, read pools for reads | Horizontal by key range splits | Horizontal, per-document and key-range hotspot limits | Horizontal by nodes |
| Transactions | Full SQL | Full SQL | Multi-row, multi-table, externally consistent | Multi-document | Single-row only |
| Zone failure | HA standby in another zone | HA standby | Built in | Built in | Built in per cluster; replicate for more |
| Region failure | Cross-region replica promotion or backup restore | Cross-region secondary cluster promotion | Multi-region configuration | Multi-region location | Replication to clusters in other regions |
| Typical trap | Connection limits, maintenance windows | Cost at small scale | Hot keys from sequential IDs | Sequential document IDs, single hot document | Sequential row keys, scans without key prefix |

## 2. Cloud SQL
- HA (regional) instances keep a standby in a second zone with synchronous replication; failover is automatic but drops connections, so clients need retry logic and short DNS or connector reconnects.
- Read replicas are asynchronous; cross-region replicas serve DR, and promoting one is a one-way operation that breaks replication.
- Use the Cloud SQL Auth Proxy or language connectors with IAM database authentication to avoid static passwords; prefer private IP via private services access or PSC and enforce `sql.restrictPublicIp`.
- Enable automated backups and point-in-time recovery; backups are tied to the instance, so also export or copy for deletion-protected retention as policy requires; enable deletion protection.
- Maintenance windows and deny periods must be set for production; Enterprise Plus edition reduces planned maintenance downtime.

Checks:
```bash
gcloud sql instances describe INSTANCE --format="value(settings.availabilityType,settings.backupConfiguration.pointInTimeRecoveryEnabled,settings.deletionProtectionEnabled)"
gcloud sql instances failover INSTANCE   # rehearsal only, in an approved window
```

## 3. AlloyDB for PostgreSQL
- A cluster has one primary instance (HA by default with a standby node) and optional read pool instances; the columnar engine accelerates analytical queries on operational data.
- Cross-region replication uses secondary clusters that can be promoted for DR; rehearse promotion and application reconnection.
- Choose AlloyDB over Cloud SQL when measured throughput, read scaling or mixed analytical load exceeds what a Cloud SQL instance delivers at acceptable cost; otherwise Cloud SQL is simpler.

## 4. Spanner
- Data is split by primary key ranges across servers; monotonically increasing keys (timestamps, sequences) send all inserts to one split. Use UUIDv4, bit-reversed sequences or a hashed prefix, and keep timestamp ordering in a secondary index only if its write rate is acceptable.
- Interleave child tables in parents when they are always accessed together; it co-locates rows and makes parent-child joins local.
- Strong reads are the default; bounded or exact staleness reads lower latency and avoid blocking, at the cost of freshness.
- Choose a regional configuration unless the RTO/RPO or latency requirement needs multi-region; multi-region configurations add write latency because commits need a quorum across regions.
- Size compute in nodes or processing units and watch high-priority CPU utilisation against Google's recommended maximums for the configuration; use the key visualizer to find hot ranges.

## 5. Firestore
- Maximum document size is 1 MiB in Standard edition (Enterprise edition allows larger documents); design documents around the read unit, and move unbounded lists to subcollections.
- Avoid sequential document IDs and high write rates to lexicographically close documents; automatic IDs are scattered to prevent hotspots. A single frequently updated document (a global counter) is a hotspot; use distributed counters.
- Queries require indexes; composite indexes are explicit and every index adds write cost. Exempt large or unqueried fields from single-field indexing.
- Location (regional or multi-region) is fixed at database creation; choose it with residency and DR requirements in mind. Enable PITR and scheduled backups for recovery from application errors.

## 6. Bigtable
- Rows are sorted by row key; all access is by key or key-range scan. Put the most selective, query-leading identifier first and avoid keys starting with timestamps or sequential IDs. Use field promotion (moving a queried field into the key) instead of filtering.
- Hard limits: row key 4 KB, a single cell value 100 MB, all values in a row 256 MB, a single mutation 200 MB. Practical rows should be far smaller; very wide or large rows hurt latency.
- Only single-row operations are atomic. Cross-row invariants need application design or a different store.
- Replication between clusters is eventually consistent by default; app profiles with single-cluster routing give read-your-writes for a given client; multi-cluster routing favours availability.
- Use Key Visualizer to find hot key ranges, and garbage collection policies (max versions, max age) per column family to bound storage.

## 7. Cloud Storage
| Class | Minimum storage duration | Retrieval fee | Use |
|---|---|---|---|
| Standard | None | None | Hot data, short-lived data |
| Nearline | 30 days | Yes | Accessed less than about monthly |
| Coldline | 90 days | Yes | Accessed less than about quarterly |
| Archive | 365 days | Yes | Retention and DR copies |

- Location type (region, dual-region, multi-region) is fixed at bucket creation; dual-region gives a known pair of regions and optional turbo replication for a faster replication target.
- Protection layers: soft delete (recover recently deleted objects), Object Versioning, retention policies with optional irreversible Bucket Lock, Object Retention Lock per object, event-based and temporary holds. Combine with copies in a separate project under different administrators for ransomware-style threats.
- Enforce uniform bucket-level access and public access prevention; grant `roles/storage.objectViewer` or narrower on buckets, never `allUsers` for private data.

## 8. Pub/Sub delivery semantics
- Default delivery is at least once; subscribers must be idempotent.
- Ordering: set an ordering key (up to 1 KB) on related messages, publish each key from one region, and enable ordering on the subscription. Per-key publish throughput is limited to 1 MBps. A redelivered message causes later messages for the same key to be redelivered too, even if acknowledged. Do not enable ordering for Dataflow subscriptions.
- Exactly-once delivery: pull and StreamingPull subscriptions only; holds only when subscribers connect to the same region; acknowledgements can fail and must be checked through the client library's ack-with-response interface; expired ack IDs return `INVALID_ARGUMENT`. Raise the minimum lease extension to reduce expiry.
- Dead-letter topics with a maximum delivery attempt count isolate poison messages; grant the Pub/Sub service agent publish rights on the dead-letter topic and subscribe rights on the source subscription.

Worked example: an order service publishes status changes keyed by `order_id` from Cloud Run services in two regions and sees out-of-order statuses. Diagnosis: messages for the same key are published to different regional endpoints, so ordering is not guaranteed. Fix: pin the publisher to one regional endpoint (or route by `order_id` to a home region), confirm the subscription has `enableMessageOrdering`, and make the consumer reject stale transitions using a version number so redeliveries are harmless.

## 9. Resilience and verification checklist
- Zone failure: Cloud SQL and AlloyDB failover rehearsed; client retry and reconnect measured.
- Region failure: replica or secondary promotion, multi-region configuration or restore exercised; DNS and connection strings switch without code changes.
- Backups: PITR enabled where offered; restore to a new instance completed and timed; restore permissions held by a separate role.
- Hotspots: key visualizer or equivalent shows no single range dominating at peak load test.
- Limits: each hard limit the design depends on (document size, row size, per-key throughput) recorded with headroom at forecast peak.
- Security: private connectivity, IAM database authentication where available, CMEK where required, perimeter coverage for the data project.
