# Migrations, Recovery, Replication and Sharding

Engine-neutral; engine-specific lock behaviour and commands live in the technology skill (for example `postgresql-engineering`).

## 1. Expand/contract migrations
Goal: every intermediate state works with both the old and new application versions, so deploys and rollbacks never require downtime.

| Phase | Schema | Application |
|---|---|---|
| Expand | Add new columns, tables or indexes (nullable or with safe defaults); nothing removed | Old version unaffected |
| Dual write | Unchanged | New version writes both old and new shapes; reads old |
| Backfill | Batched copy of historical data into the new shape, throttled and resumable | Unchanged |
| Verify | Compare old and new representations (counts, checksums, sampled diffs) | Unchanged |
| Switch reads | Unchanged | Read new shape behind a flag; monitor; fall back if needed |
| Contract | Remove old columns, constraints, triggers after all readers are gone | Stop writing old shape first |

Rules:
- Separate schema change deploys from application deploys.
- Never combine a rename with code that depends on it in one step; renames are add-new plus copy plus remove-old.
- Add constraints in a non-validating form first where the engine supports it, then validate separately.
- Build indexes online where supported; measure lock acquisition with timeouts.
- Backfills: small batches, commit per batch, pause between batches, watch replication lag and lock waits, resumable by key range.
- Rollback plan per step: expand steps are reversible by dropping new objects; contract steps are irreversible, so take a backup or keep a copy until confident.
- Rehearse on production-sized data; record durations.

## 2. Backup, restore and point-in-time recovery
| Approach | RPO | Notes |
|---|---|---|
| Periodic logical dump | Time since last dump | Portable, selective restore; slow at scale |
| Periodic physical or snapshot backup | Time since last backup | Fast restore of the whole instance |
| Physical backup plus continuous log archiving | Seconds to minutes | Enables point-in-time recovery to just before a bad change |
| Replica | Near zero for hardware loss | Not a backup: deletes and corruption replicate too |
| Delayed replica | Configurable delay | Quick recovery from recent logical mistakes |

Backup requirements:
- Define RPO and RTO per data store with the business; choose methods that meet them.
- Encrypt backups, restrict access separately from production, and keep at least one copy isolated (different account, region or immutable storage) to survive ransomware or account compromise.
- Monitor backup jobs and log archiving continuously; a gap in archived logs breaks PITR from that point.
- Restore tests on a schedule: restore to a fresh environment, recover to a target time, run integrity checks and application smoke tests, measure elapsed time against RTO.
- Document the procedure so someone other than the author can execute it under pressure.

## 3. Replication and failover
| Mode | Durability on primary failure | Latency cost | Use |
|---|---|---|---|
| Asynchronous | Recent commits can be lost | None | Read scaling, cross-region DR with stated RPO |
| Synchronous (one or quorum) | No loss of acknowledged commits if a synchronous replica survives | Round trip to replica per commit | Critical data within a region |
| Semi-synchronous variants | Engine-specific | Partial | Verify exact guarantees |

Read replica consistency:
- Replicas lag; reading your own write from a replica may return stale data. Route read-after-write paths to the primary, or wait for the replica to reach the write's log position, or use session stickiness.
- Monotonic reads: pin a session to one replica so time does not appear to go backwards.

Failover:
- Automated failover needs reliable failure detection, a single elected new primary, and fencing of the old primary (otherwise split brain causes divergent writes).
- Clients must discover the new primary (DNS with low TTL, proxy, or multi-host connection strings) and retry idempotently.
- With asynchronous replication, failover loses the unreplicated tail; decide in advance whether automatic failover is acceptable given that loss.
- Rehearse failover; measure detection time, promotion time, client reconnection and data loss.

## 4. Sharding
| Strategy | How | Strengths | Weaknesses |
|---|---|---|---|
| Hash of key | shard = hash(key) mod N or consistent hashing | Even distribution | Range queries scatter; resharding moves data |
| Range of key | Key ranges per shard | Efficient range scans | Hot spots on monotonically increasing keys |
| Directory / lookup | Mapping table from key (tenant) to shard | Flexible placement, move tenants individually | Directory is critical infrastructure |
| Geographic | By region | Data residency, latency | Cross-region queries |

Before sharding, exhaust: query and index optimisation, read replicas, caching, vertical scaling, partitioning within one node, archiving cold data, and splitting by service boundary.

Choosing a shard key:
- High cardinality and even load; present in nearly every query (tenant id in multi-tenant systems).
- Keeps transactions within one shard wherever possible.
- Avoid keys that concentrate writes (timestamps, sequential ids under range sharding).

Consequences to design for: cross-shard queries (scatter-gather with latency of the slowest shard), cross-shard transactions (avoid, or use sagas or a database with distributed transactions), global uniqueness (UUIDs or allocated ranges), resharding (plan from day one with many logical shards mapped to fewer physical nodes), and per-shard backups with consistent restore points.

## 5. Storage selection quick guide
| Workload | Typical fit |
|---|---|
| Transactions with relations and constraints | Relational database |
| Flexible documents read and written as a whole | Document store |
| Very high-rate simple key lookups, caching, counters | Key-value store |
| Relationship traversal (multi-hop) | Graph database |
| Metrics and time-bucketed events | Time-series database or columnar store with time partitioning |
| Text relevance search, faceting | Search engine |
| Large analytical scans and aggregations | Columnar warehouse or lakehouse |
| Similarity search on embeddings | Vector index (standalone or as an extension of an existing database) |

Prefer adding a capability to an existing well-operated store (for example full-text or vector extensions) when scale and requirements allow; each new store adds backup, security, monitoring and on-call burden.
