# Delivery Semantics, Consumer Operations and CDC

Freshness: configuration names and defaults below follow Apache Kafka 4.x Java clients; other Kafka-compatible brokers and clients differ, so check their current documentation; last reviewed 2026-12.

## 1. Delivery guarantees end to end
A guarantee holds only if every hop supports it: producer to broker, broker to processor, processor state, processor to sink.

| Hop | Risk | Control |
|---|---|---|
| Producer to broker | Retries create duplicates or reorder | Idempotent producer (`enable.idempotence=true` with `acks=all`, the Java client default since 3.0 unless conflicting settings disable it); stable event ids |
| Broker durability | Acknowledged write lost on leader failure | Replication factor of at least 3, `min.insync.replicas=2` with `acks=all`, no unclean leader election |
| Processor | Crash between side effect and offset commit | Commit offsets after durable effects (at-least-once) or atomically with outputs (transactions/checkpoints) |
| Sink | Redelivered events applied twice | Idempotent upsert keyed deterministically, dedup table, or transactional sink |

Patterns:
- **At-least-once plus idempotent sink** (default recommendation): simplest operationally; correct when every write is an upsert or guarded by a unique event id.
- **Transactional consume-transform-produce**: producer with a `transactional.id` writes outputs and the consumed offsets in one transaction; downstream consumers use `isolation.level=read_committed`. Works within the broker; external side effects are not covered.
- **Checkpoint-coordinated two-phase-commit sinks**: processors pre-commit on checkpoint and commit on checkpoint completion; sink must support transactions and timeouts must exceed checkpoint intervals.
- **Transactional outbox** for services: write business row and outbox row in one database transaction; a relay or CDC publishes outbox rows. Avoids the dual-write problem (database commit succeeds, publish fails, or the reverse).

Exactly-once claims to challenge: "the broker is exactly-once" (only within its transactions), "we dedupe in memory" (lost on restart), "offsets are committed atomically" (with what?).

## 2. Partitioning and ordering
- Ordering holds per partition only. Choose the key as the entity whose events must be ordered (account, order, device).
- Changing partition count remaps keys (hash modulo count), breaking ordering across the change boundary; plan partition counts for growth and treat increases as migrations.
- Keep the key stable through repartitions; a stage keyed differently loses the original ordering guarantee.
- Skew: a few heavy keys overload one partition. Options: split the heavy keys into sub-keys with a downstream merge (ordering then holds only per sub-key), isolate heavy tenants on dedicated topics, or pre-aggregate at the producer.

## 3. Consumer groups and rebalancing
| Setting (Kafka-style) | Purpose | Guidance |
|---|---|---|
| `group.id` | Partitions divided among members | One group per logical application |
| `enable.auto.commit` | Periodic background commits | Disable for at-least-once correctness; commit after processing |
| `max.poll.interval.ms` | Max time between polls before eviction | Must exceed worst-case batch processing time |
| `session.timeout.ms` / heartbeats | Failure detection | Lower detects faster but risks false evictions under GC pauses; broker-controlled under the newer protocol |
| `partition.assignment.strategy` | Assignment algorithm (classic protocol only) | Cooperative incremental assignment avoids stop-the-world rebalances |
| `group.instance.id` | Static membership | Restarts within the session timeout do not trigger rebalances |

From Kafka 4.0 the incremental consumer rebalance protocol is generally available: enable it with `group.protocol=consumer` (classic stays the client default). Assignment, heartbeat interval and session timeout then move to the broker; `partition.assignment.strategy`, `heartbeat.interval.ms` and `session.timeout.ms` are no longer usable, `group.remote.assignor` optionally picks a server-side assignor, and client-side custom assignors are not supported. Groups convert online when the classic assignor embeds no custom metadata.

Rebalance safety:
- In the partition-revoked callback, finish or abandon in-flight work and commit offsets for completed records.
- Never rely on in-memory state surviving reassignment; store it externally or in the processor's managed state.
- Parallelism ceiling equals partition count; extra consumers sit idle.

## 4. Backpressure and flow control
- Pull-based consumers naturally slow down; lag grows instead of memory. Alert on lag expressed as time (age of oldest unprocessed event), not only record counts.
- Bound in-process queues; when full, pause fetching from partitions (consumer `pause`/`resume`) rather than buffering unboundedly.
- Protect sinks with concurrency limits and batching; respect sink rate limits with backoff and jitter.
- Autoscale consumers on lag only up to the partition count; scale the sink too or you move the bottleneck.

## 5. Poison messages and dead letters
- Classify errors: transient (sink timeout: retry with backoff), permanent (schema or validation failure: dead-letter), bug (code exception on valid input: stop and alert, because dead-lettering everything hides an outage).
- Dead-letter record contents: original key and value bytes, headers, source topic/partition/offset, error class and message, processor version, timestamp.
- Ordering caveat: skipping a poison event for a key and processing later events for the same key can break per-key invariants; for strict ordering, park the whole key until resolved.

## 6. Replay and reprocessing
Reasons: bug fix, new derived dataset, recovery after sink loss.

Approaches:
- **Reset offsets** for a stopped group (dry run first):
  ```bash
  kafka-consumer-groups.sh --bootstrap-server broker:9092 --group orders-projector \
    --topic orders.v3 --reset-offsets --to-datetime 2026-12-19T00:00:00.000 --dry-run
  # re-run with --execute only after review and authorization; the group must have no active members
  ```
- **Restore from savepoint** for stateful processors, optionally with modified logic where state compatibility allows.
- **Parallel reprocess into a new output** (blue-green): run the fixed job into `v2` tables or topics, reconcile against `v1`, then switch consumers. Safest when outputs feed external side effects.
- **Backfill via batch** over the retained log or the archived copy, then hand over to streaming at a known offset.

Side effects (emails, payments, webhooks) must be suppressed or deduplicated during replay.

## 7. Change data capture
How it works: the connector takes a consistent snapshot of selected tables, records the log position at that snapshot, then streams committed changes (inserts, updates, deletes) from the database log in commit order.

| Source | Prerequisites (verify per version and managed service) |
|---|---|
| PostgreSQL | `wal_level = logical`, a logical replication slot (for example with the `pgoutput` plugin), a publication, replica identity for update/delete before-images |
| MySQL/MariaDB | Row-based binary logging with full row images, binlog retention long enough for connector outages, unique server id for the connector |
| SQL Server / others | Engine-specific CDC features or log readers |

Design rules:
- Partition CDC topics by primary key so changes to a row stay ordered.
- Propagate deletes as delete events plus tombstones for compacted topics.
- Include source metadata (transaction id, log position, commit timestamp) for dedup and ordering at the sink; apply changes only if the incoming position is newer than the stored one.
- Schema changes: additive columns flow through; renames and type changes need a coordinated contract change.
- Low-traffic databases: emit heartbeats so the slot or log position advances and the source can recycle log files.
- Monitor source log retention (retained WAL per slot, binlog files) and connector lag; an abandoned slot can fill the primary's disk.
- Initial snapshot of large tables loads the source; schedule it, throttle it, or snapshot from a replica where supported.
- CDC exposes every column including sensitive ones; filter columns at the connector and classify the topics.

## 8. Schema registry operations
- One subject per topic value (and key) with a compatibility mode matching the consumer upgrade order; prefer full or full-transitive for long-retention topics.
- Producers register schemas in CI or deployment, not ad hoc at runtime in production.
- Consumers should tolerate unknown fields and use defaults for missing optional fields.
- Track which schema versions are still being produced and consumed before deleting any.

## 9. Validation tests for delivery semantics
1. Produce N events with unique ids, including deliberate duplicates and out-of-order timestamps.
2. Kill the processor mid-stream at random points several times; restart from checkpoint.
3. Force a rebalance by adding and removing consumers.
4. Compare sink state with the expected state computed in batch from the input set; require zero missing and zero double-applied events.
5. Repeat with broker leader failover and sink timeouts injected.
