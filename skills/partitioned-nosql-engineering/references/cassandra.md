# Apache Cassandra

Freshness: verify against the Apache Cassandra documentation and the `cassandra.yaml` shipped with the deployed version; last reviewed 2026-12. At that time 5.0 was the latest GA line (5.0.9), 4.1 and 4.0 were still maintained, and 6.0 was in alpha. Managed Cassandra-compatible services (Amazon Keyspaces, DataStax Astra, Azure Managed Instance for Apache Cassandra) and ScyllaDB differ in features and limits; check their own documentation.

## 1. Data modelling procedure
1. List queries first (for example: Q1 "readings for device D on day X, newest first"; Q2 "devices for tenant T"). Each high-rate query gets its own table.
2. For each table choose `PRIMARY KEY ((partition columns), clustering columns)`. Every query must supply all partition columns with equality and a left-to-right prefix of the clustering columns (range allowed only on the last column supplied).
3. Estimate partition size: rows per partition x average row bytes over the retention period. Community practice keeps partitions well below about 100 MB and a few hundred thousand rows; this is a rule of thumb, not a documented hard limit. Large partitions slow reads, compaction, repair and streaming.
4. Denormalise: write the same fact to every table that serves a query, using a logged batch only when the tables must stay in step and the batch is small. Accept that logged batches are atomic but not isolated.
5. Use `static` columns for per-partition attributes (for example a device's model on every day bucket), not repeated per row.
6. Avoid collections that grow without limit. Large `list`/`map` columns are read and rewritten as a whole, and overwriting a collection writes a tombstone.

Worked example: an IoT table keyed by `device_id` alone grew to multi-GB partitions for chatty devices, with p99 reads above 2 s and compaction stalls. Redesign: `PRIMARY KEY ((device_id, day), ts)`, TTL 30 days, UCS compaction. Backfill reads old partitions by token range and writes into the new table at a capped rate. The application reads both tables during cutover and switches when the backfill checkpoint reaches the end.

## 2. Consistency and replication
- Use `NetworkTopologyStrategy` with RF 3 per datacentre for production keyspaces: `CREATE KEYSPACE app WITH replication = {'class': 'NetworkTopologyStrategy', 'dc1': 3, 'dc2': 3};`.
- Strong per-DC read-your-writes: `LOCAL_QUORUM` writes plus `LOCAL_QUORUM` reads (2 + 2 > 3). Writes acknowledged locally reach the other DC asynchronously.
- `QUORUM` across DCs counts replicas in all DCs and adds cross-region latency to every request. `EACH_QUORUM` (writes) requires a quorum in every DC.
- `ONE`/`LOCAL_ONE` is suitable only where stale or lost reads are acceptable.
- A write timeout does not mean the write failed. Retry only idempotent statements (no counters, no list appends, no non-idempotent LWT without read-back).
- Hinted handoff and read repair reduce divergence but do not replace regular anti-entropy repair.

## 3. Lightweight transactions (LWT)
- `IF NOT EXISTS`, `IF EXISTS` and `IF col = value` run Paxos among the partition's replicas. They are linearisable for that partition only.
- Paxos v1 (default `paxos_variant: v1`) costs four round trips for a write and three for a read. Paxos v2 needs two round trips for a write and one or two for a read. Enable v2 when every node runs 4.1 or later: set `paxos_variant: v2`, run `nodetool repair --full -pr` across the cluster (Paxos repair prerequisites), then do a rolling restart. Reverting to v1 is documented as safe.
- With v2 and `paxos_state_purging: repaired`, the commit consistency level `ANY` is documented as safe, reducing commit cost.
- Contention on the same partition causes retries and timeouts. Keep LWT off hot keys and do not mix LWT and non-LWT writes on the same cells.
- Serial consistency: `LOCAL_SERIAL` for single-DC linearisability, `SERIAL` across DCs.

## 4. Secondary indexes and views
| Option | Status in 5.0 | Use |
|---|---|---|
| Query table maintained by the application | Recommended | High-rate alternate access paths |
| Storage-Attached Index (SAI) `CREATE INDEX ... USING 'sai'` | GA in 5.0 | Filtering on non-key columns, ideally with the partition key supplied, numeric ranges, combining several indexed predicates. Term-size guardrails exist |
| Legacy secondary index (2i), `default_secondary_index: legacy_local_table` | Supported | Low-cardinality columns within partitions. Poor for high-cardinality lookups across the cluster |
| SASI | Disabled by default (`sasi_indexes_enabled: false`) | Avoid; superseded by SAI |
| Materialized views | Disabled by default (`materialized_views_enabled: false`), experimental | Not for production. Views can diverge from base tables without a supported repair path |

Index queries without the partition key fan out to many nodes. Measure them at realistic data volume before accepting.

## 5. TTL, tombstones and guardrails
- Deletes, TTL expiry, writing `null` and collection overwrites all create tombstones. Tombstones are purged by compaction only after `gc_grace_seconds` (default 864000 seconds, 10 days) and only if all fragments of the data are in the compacted SSTables.
- Repair every table on every node within `gc_grace_seconds`. Otherwise a replica that missed the delete can resurrect data after the tombstone is purged elsewhere.
- Thresholds in 5.0 `cassandra.yaml`: `tombstone_warn_threshold: 1000` and `tombstone_failure_threshold: 100000` tombstones scanned per query. Hitting the failure threshold aborts the read.
- Batch guardrails: `batch_size_warn_threshold: 5KiB`, `batch_size_fail_threshold: 50KiB`.
- Partition size guardrails (`partition_size_warn_threshold`, `partition_size_fail_threshold`) exist but are disabled (null) by default. When set, they are checked per SSTable at flush and compaction. Set a warn threshold in new clusters to catch growth early.
- Patterns to avoid: using a table as a queue (insert then delete), deleting individual rows in a partition that is read in full, and writing explicit `null` for unset columns (use unset values in prepared statements).
- Prefer TTL at write time (`USING TTL` or `default_time_to_live`) with time-ordered data so whole SSTables expire together.
- In 5.0, TTL expiry beyond 2038 (up to 2106) needs `storage_compatibility_mode: NONE`. The default is `CASSANDRA_4`, upgraded via `UPGRADING` then `NONE` after all nodes run 5.0.

## 6. Compaction
| Strategy | Fit | Caveats |
|---|---|---|
| UnifiedCompactionStrategy (UCS, 5.0) | Recommended default for most workloads; can be configured to behave like STCS, LCS or TWCS; parameters can change without full recompaction | Newer; follow upgrade notes. Migrate from LCS with `'scaling_parameters': 'L10'` |
| SizeTieredCompactionStrategy (STCS) | Write-heavy, insert-mostly tables; default when nothing is specified | Needs large free disk headroom for big compactions; reads may touch many SSTables |
| LeveledCompactionStrategy (LCS) | Read-heavy tables with frequent updates | Higher write amplification and I/O |
| TimeWindowCompactionStrategy (TWCS) | Time series with TTL written in time order | Out-of-order writes and explicit deletes spoil window expiry |

Monitor pending compactions and disk free space. Running out of disk during compaction is a common outage cause.

## 7. Diagnostics
| Need | Command or source |
|---|---|
| Per-table latency, SSTable counts, partition size maxima, tombstones per read | `nodetool tablestats keyspace.table`, `nodetool tablehistograms keyspace table` |
| Hot partitions right now | `nodetool toppartitions keyspace table <duration_ms>` |
| Compaction backlog | `nodetool compactionstats` |
| Thread pool saturation and dropped messages | `nodetool tpstats` |
| Which nodes own a key | `nodetool getendpoints keyspace table <key>` |
| Ring and node status | `nodetool status`, `nodetool describecluster` (schema agreement) |
| Per-query path | `TRACING ON` in cqlsh, or driver tracing for a sampled request |
| Warnings | `system.log` entries for large partitions, tombstone thresholds, batch sizes, GC pauses |
| Virtual tables (4.0+) | `system_views` keyspace for settings, thread pools, clients |

Command names above are long-standing but options differ between versions. Check `nodetool help <command>` on the deployed version.

## 8. Operations, backup and upgrades
- Snapshots (`nodetool snapshot`) are local hard links per node. Ship them off-host with the schema, and include incremental backups or commit log archiving if a finer RPO is needed. Restore by loading SSTables (`sstableloader` or import) into a cluster with matching schema, and rehearse it.
- Scaling: add nodes one at a time (vnodes or token allocation per version guidance) and run `nodetool cleanup` on existing nodes afterwards to drop data they no longer own.
- Upgrades: upgrade one node at a time within supported paths, keep schema changes frozen during the rolling upgrade, then run `upgradesstables` if the release notes require it. For 5.0, move `storage_compatibility_mode` only after every node is upgraded.
- CDC: enabling `cdc_enabled` and `cdc=true` per table keeps commit log segments for a consumer. Space is bounded by `cdc_total_space` and writes fail when it fills without consumption, so monitor the consumer. Debezium-style connectors read these segments. Ordering holds per node and duplicates across replicas must be deduplicated.

## 9. Review checklist
- Keyspaces use `NetworkTopologyStrategy`, RF 3 per DC; drivers use DC-aware, token-aware load balancing with `LOCAL_*` levels.
- No production `ALLOW FILTERING`, materialized views or SASI.
- Largest partitions measured and bounded; partition size warn guardrail configured.
- Repair schedule completes within `gc_grace_seconds` on every table.
- Compaction strategy chosen per table with disk headroom monitored.
- LWT use limited and on Paxos v2 where versions allow.
- Snapshot and restore rehearsed; upgrade path documented.
