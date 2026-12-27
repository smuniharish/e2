# Partitioned NoSQL Engineering: key concepts, implementation patterns, troubleshooting

Detail moved out of [SKILL.md](../SKILL.md) so the skill stays small enough to load in full. Read it when the task needs it.

## Key concepts

- **Partition key**: hashed to place data on nodes or partitions. All items sharing it form a partition (Cassandra) or item collection (DynamoDB). It decides load distribution and the unit of efficient reads.
- **Clustering columns / sort key**: order rows inside a partition and enable range queries within it. Queries must supply the partition key and a prefix of the clustering order.
- **Query-first modelling**: one table (or one index) per access pattern, with data denormalised and duplicated on write. Joins and ad hoc filters are not available at scale.
- **Hot partition**: a key receiving a disproportionate share of traffic or data. Per-partition limits apply regardless of total table capacity.
- **Tunable consistency** (Cassandra): the client picks a consistency level per request (`ONE`, `QUORUM`, `LOCAL_QUORUM`, `ALL`, and others). With replication factor RF, reads and writes overlap when read replicas + write replicas > RF.
- **Lightweight transactions (LWT)**: Paxos-based compare-and-set (`IF NOT EXISTS`, `IF col = x`). They are linearisable per partition and cost several extra round trips.
- **DynamoDB read consistency**: eventually consistent by default; strongly consistent reads are available on tables and LSIs, not on GSIs or streams.
- **Conditional writes and transactions** (DynamoDB): a condition expression makes a single-item write atomic and conditional; `TransactWriteItems` and `TransactGetItems` give all-or-nothing operations across up to 100 items in one account and region.
- **Tombstones** (Cassandra): deletes, TTL expiry and null writes create markers that must be read past until compaction purges them after `gc_grace_seconds`.
- **Compaction**: merges SSTables, purges expired data and tombstones. Strategy choice (UCS, STCS, LCS, TWCS) trades write amplification, read amplification and space.
- **Capacity modes** (DynamoDB): on-demand (pay per request) or provisioned (with optional auto scaling). Per-partition limits apply in both.
- **Streams / CDC**: an ordered change log per item (DynamoDB Streams, 24-hour retention) or per node commit log segments (Cassandra CDC).

## Implementation patterns

- **Time-bucketed partition** (Cassandra):
  ```sql
  CREATE TABLE telemetry.readings_by_device_day (
    device_id uuid, day date, ts timestamp, metric text, value double,
    PRIMARY KEY ((device_id, day), ts, metric)
  ) WITH CLUSTERING ORDER BY (ts DESC, metric ASC)
    AND default_time_to_live = 2592000
    AND compaction = {'class': 'UnifiedCompactionStrategy'};
  ```
  Readers query `WHERE device_id = ? AND day = ?` and iterate days for longer ranges.
- **Uniqueness with LWT**: `INSERT INTO users_by_email (email, user_id) VALUES (?, ?) IF NOT EXISTS;` Check `[applied]` and handle `false`. Use `SERIAL`/`LOCAL_SERIAL` for the Paxos phase and treat write timeouts as unknown outcome (read back with `SERIAL`).
- **Optimistic locking** (DynamoDB): `UpdateItem` with `ConditionExpression: "version = :v"` and `SET version = :v_next`. On `ConditionalCheckFailedException`, re-read and retry or surface a conflict.
- **Idempotent transaction** (DynamoDB): `TransactWriteItems` with a stable `ClientRequestToken` derived from the business operation id, so client retries within the idempotency window do not double-apply.
- **Write sharding for a hot key**: append a suffix `#0..N-1` (random or hash of a secondary attribute) on write; read with N parallel queries and merge. Choose N from peak rate divided by the per-partition limit, with headroom.
- **Sparse GSI**: only items with the index key attribute appear in the GSI, for example `status_open = "Y"` set on open orders and removed on close, giving a cheap "open orders" index.
- **Backfill**: scan with parallel segments (DynamoDB `Scan` with `Segment`/`TotalSegments`, Cassandra token-range splits), rate limited below spare capacity, writing idempotently and checkpointing progress per segment.
- **Dual write migration**: write to old and new stores (or capture CDC from old), backfill history, compare reads (shadow reads with diff counting), switch reads, then stop old writes after a rollback window.

## Troubleshooting

1. Confirm the symptom scope: one key, one table, one node or region, or the whole cluster. Check recent deployments, schema changes and traffic shifts.
2. **DynamoDB throttling**: check `ThrottledRequests`, `ReadThrottleEvents`, `WriteThrottleEvents` per table and GSI, plus consumed against provisioned capacity. Enable CloudWatch Contributor Insights to find the most accessed and throttled keys. Check whether throttling is on a GSI.
3. **Cassandra latency**: check per-table latency histograms and partition sizes (`nodetool tablestats`, `nodetool tablehistograms`), the hottest partitions (`nodetool toppartitions`), pending compactions (`nodetool compactionstats`) and thread pool backlog (`nodetool tpstats`). Read node logs for tombstone and large-partition warnings.
4. Trace a slow query (`TRACING ON` in cqlsh, or driver request tracing) to see replicas contacted, tombstones scanned and time per stage.
5. Check consistency failures: `UnavailableException` means too few replicas were alive for the level; timeouts mean replicas did not answer in time. Do not "fix" either by lowering consistency without agreeing the correctness impact.
6. For unknown outcomes after timeouts (LWT, transactions, conditional writes), read back with the strongest available read before retrying.
7. Record findings and the change made, then re-run the load or reproduction to confirm.
