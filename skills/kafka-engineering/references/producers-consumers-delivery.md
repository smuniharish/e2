# Producers, Consumers and Delivery in Kafka

Freshness: configuration names and defaults follow the Apache Kafka 4.4 Java clients and brokers; librdkafka-based and other clients use similar names with different defaults, so check the client in use; last reviewed 2026-12.

## 1. Producer internals that matter for correctness

### Send path
`send()` serialises the record, chooses a partition, appends it to a per-partition batch in the record accumulator (bounded by `buffer.memory`) and returns a future. A sender thread drains ready batches (full at `batch.size` or older than `linger.ms`) into produce requests. Consequences:
- `send()` blocks up to `max.block.ms` when the buffer is full or metadata is missing; that is producer-side backpressure, not a broker error.
- A record is not durable until its callback reports success. Fire-and-forget code that ignores the callback loses data silently on timeout.
- `delivery.timeout.ms` bounds the whole life of a record (queueing, retries, in-flight); it must be at least `linger.ms + request.timeout.ms`. Prefer tuning it over `retries`.

### Idempotence and ordering
With idempotence the broker tracks producer id, epoch and per-partition sequence numbers, rejecting duplicates and out-of-order sequences. It requires `acks=all`, `retries > 0` and `max.in.flight.requests.per.connection <= 5`. If those are set inconsistently and idempotence was not explicitly enabled, the client silently disables it; if it was explicitly enabled, construction fails. Setting `enable.idempotence=true` explicitly is therefore a cheap guard.

Without idempotence, `retries > 0` with more than one in-flight request can reorder batches within a partition.

### Partitioner behaviour
- Keyed records: partition chosen by hashing the serialised key modulo partition count. Any change in key serialisation (for example switching from string to Avro key) moves keys to different partitions, breaking ordering just like a partition-count change.
- Unkeyed records: the default partitioner sticks to one partition until roughly `batch.size` bytes are produced, then switches, which yields larger batches than round-robin.
- Custom partitioners must be deterministic and identical across every producer of a topic; mixed-language producers (librdkafka uses a different default hash) need an explicit agreement.

## 2. Transactions: scope, fencing and limits

### What a transaction covers
A transaction atomically commits records to any number of partitions plus consumer-group offsets (via `sendOffsetsToTransaction`). It does not cover writes to databases, caches, HTTP calls or other clusters. Kafka Streams with `processing.guarantee=exactly_once_v2` uses the same mechanism.

### Lifecycle and zombie fencing
1. `initTransactions()` registers the `transactional.id` with the transaction coordinator, bumps the epoch, and aborts or completes any transaction left by a previous instance with the same id.
2. Records written within `beginTransaction()` ... `commitTransaction()` become visible to `read_committed` consumers only after the commit markers are written.
3. A crashed instance that wakes up later (a zombie) has an older epoch; its writes fail with `ProducerFencedException` or `InvalidProducerEpochException`. The only correct response is to close the producer.

Assign `transactional.id` values that are stable per logical producer instance (for example application name plus input partition or pod ordinal). Random ids on every start defeat fencing.

### Timeouts
- Producer `transaction.timeout.ms` (default 60 s) is the time after which the coordinator aborts an open transaction; it must not exceed the broker's `transaction.max.timeout.ms` (default 15 minutes) or initialisation fails.
- A long-open transaction holds back the last stable offset; every `read_committed` consumer of those partitions stops advancing until it commits, aborts or times out. Keep transactions short and alert on the gap between log end offset and LSO.
- Stream processors that commit Kafka transactions on checkpoint completion (Flink's exactly-once Kafka sink) need a transaction timeout larger than the maximum checkpoint duration plus restart time, which usually means raising the broker maximum too.
- Kafka 4.x adds `transaction.two.phase.commit.enable` for clients that participate in an external two-phase commit; transactions from such clients do not expire, so use it only with a coordinator that guarantees completion.

### Operational tooling
`kafka-transactions.sh` lists, describes and finds hanging transactions and, as a last resort with authorization, aborts them. Aborting another application's transaction can discard data it believes is pending; coordinate with its owner.

## 3. Consumer groups in depth

### Classic protocol
Members join, the coordinator elects a leader, the leader computes assignments client-side. `CooperativeStickyAssignor` (incremental: only revoked partitions pause) is the right choice on classic; `RangeAssignor` (eager, contiguous per-topic ranges) suits only co-partitioned custom joins.

The client default list is `[RangeAssignor, CooperativeStickyAssignor]`. Migrate to cooperative with two rolling bounces: first deploy with both assignors listed with cooperative first, then deploy again with only the cooperative assignor.

### Consumer protocol (KIP-848)
GA from Kafka 4.0 and enabled on the broker when the 4.0 metadata upgrade is finalized; clients opt in with `group.protocol=consumer` (the client default stays `classic` in 4.4). Changes:
- Assignment is computed by the group coordinator (`group.remote.assignor` chooses among broker `group.consumer.assignors`); there is no group-wide synchronisation barrier, so one slow member no longer stalls everyone.
- Session timeout and heartbeat interval are broker group settings (`group.consumer.session.timeout.ms` default 45 s, `group.consumer.heartbeat.interval.ms` default 5 s); the client-side `session.timeout.ms`, `heartbeat.interval.ms` and `partition.assignment.strategy` are rejected.
- Client-side custom assignors are not supported; applications that embed custom metadata in the classic protocol need redesign before moving.
- Once groups use the new protocol, downgrading the cluster below the version that introduced it is restricted; read the upgrade notes before finalizing.

Migration procedure for an existing group:
1. Confirm brokers run 4.x with the upgrade finalized and that clients are 4.x Java clients (or a client library that documents KIP-848 support).
2. Remove `partition.assignment.strategy`, `session.timeout.ms` and `heartbeat.interval.ms` from the client config; add `group.protocol=consumer`.
3. Roll consumers one at a time; a mixed group converts online when the classic assignment carries no custom metadata.
4. Watch `kafka-consumer-groups.sh --describe --group <g> --state` and lag during the roll; roll back by redeploying with `group.protocol=classic`.

### Static membership
`group.instance.id` lets a restarted member reclaim its partitions without a rebalance if it returns within the session timeout. Ids must be unique per member and stable across restarts (pod ordinal, host name). Duplicates fence each other.

### Poll loop discipline
- `max.poll.interval.ms` (default 5 minutes) bounds time between `poll()` calls; exceeding it removes the member. Bound per-poll work with `max.poll.records` (default 500) rather than raising the interval indefinitely.
- Do slow work outside the poll thread only with explicit `pause()` of the affected partitions and commits restricted to completed offsets; otherwise ordering and commit correctness are lost.
- In `onPartitionsRevoked` (classic cooperative) or the equivalent callback, finish or abandon in-flight work and commit completed offsets synchronously; in `onPartitionsLost` do not commit, because another member may already own the partitions.

## 4. Offset commit strategies
| Strategy | Guarantee | Cost | Notes |
|---|---|---|---|
| Auto-commit (`enable.auto.commit=true`) | At-least-once only if processing is synchronous inside the poll loop; at-most-once if work is handed to other threads | Lowest | Commits on the next poll and on close; unsafe with async work |
| Sync commit per batch after processing | At-least-once | Moderate | Simple and common |
| Async commit with sync commit on revoke and shutdown | At-least-once | Low | Async failures are not retried in order; rely on the final sync commit |
| Offsets stored with output in the sink (same database transaction) | Effectively-once for that sink | Requires `seek()` on assignment from stored offsets | Use when the sink is transactional and duplicates are unacceptable |
| Transactional produce with `sendOffsetsToTransaction` | Exactly-once within Kafka | Transaction overhead | Output must be Kafka topics |

Commit the offset of the next record to read (last processed offset + 1). Committing the processed offset itself causes one duplicate per partition on every restart.

## 5. Backpressure and flow control
- When a downstream dependency slows, call `pause(partitions)`, keep calling `poll()` (heartbeats and group membership continue; paused partitions return no records), and `resume()` when capacity returns.
- Bound in-memory work queues by records and bytes; size `fetch.max.bytes` and `max.partition.fetch.bytes` so one poll cannot exceed memory with large records.
- For retries of transient sink failures, retry in place with backoff while the partition is paused; for permanent failures, write to a dead-letter topic with source topic, partition, offset and error headers, then continue.

## 6. Lag diagnosis
Lag is log end offset minus committed offset per partition. Measure it from both sides:
```bash
kafka-consumer-groups.sh --bootstrap-server "$BS" --command-config admin.properties \
  --describe --group orders-projector            # CURRENT-OFFSET, LOG-END-OFFSET, LAG, CONSUMER-ID
kafka-consumer-groups.sh --bootstrap-server "$BS" --command-config admin.properties \
  --describe --group orders-projector --members --verbose   # assignment per member
```
Client metrics: `records-lag-max` and `records-lead-min` (a lead near zero means retention is about to delete unread data). Alert on time lag against the freshness objective, not only record counts.

Worked diagnosis: lag grows only on partition 7 of 24.
1. `--describe --members --verbose` shows partition 7 assigned to a live member, so it is not orphaned.
2. Committed offset on partition 7 has not moved for 20 minutes while other partitions advance: a poison record or a hot key.
3. Read the record at the committed offset (`kafka-console-consumer.sh --partition 7 --offset <n> --max-messages 1`) after checking that the data may be viewed; a deserialisation error confirms a poison record.
4. Fix: route to the dead-letter topic in code; if the consumer is a strict-ordering consumer, park the key instead of skipping.

## 7. Partition count sizing
Inputs: target peak throughput T (MB/s), measured per-partition producer throughput P and consumer throughput C on your hardware, message key distribution, and expected growth over the topic's lifetime.

Partitions >= max(T / P, T / C, peak consumer instances), rounded up to allow growth without remapping. Example: T = 120 MB/s at peak, P = 25 MB/s, C = 8 MB/s (sink-bound), 12 consumer instances planned: max(4.8, 15, 12) = 15; with two years of 50 percent annual growth, 15 x 2.25 = about 34; choose 36 (divisible by 2, 3, 4, 6, 9, 12 for even consumer spread).

Costs of over-partitioning: more broker files and memory, more controller metadata, smaller producer batches and longer unavailability on broker failure.

Increasing partitions: `kafka-topics.sh --alter --topic t --partitions N` is online but remaps keys; partitions cannot be decreased. For ordered topics, create a new topic, dual-write or bridge, drain consumers of the old topic, then switch.

## 8. Offset resets and rollback
An offset reset is an authorised production change: rewinding replays side effects into sinks, and moving forward skips records, which is irreversible once retention deletes them.
```bash
# 1. Stop every member; the tool refuses to reset a group with active members.
# 2. Save the current position as the rollback point.
kafka-consumer-groups.sh --bootstrap-server "$BS" --command-config admin.properties --group orders-projector \
  --reset-offsets --all-topics --to-current --dry-run --export > orders-projector-before.csv
# 3. Preview, then apply, the intended reset.
kafka-consumer-groups.sh --bootstrap-server "$BS" --command-config admin.properties --group orders-projector \
  --reset-offsets --topic orders.v1 --to-datetime 2026-12-01T00:00:00.000 --dry-run
#    re-run with --execute instead of --dry-run after review
# Rollback: --reset-offsets --from-file orders-projector-before.csv --execute (group stopped again)
```
- Rewind only when the sink is idempotent or the replayed range is agreed with the sink owner.
- `--to-datetime` resolves per partition by record timestamp; producer-set timestamps that are wrong or out of order shift the start point, so check the dry-run offsets against known records.
- For transactional or `read_committed` pipelines, reset the input group only; output topics already contain the earlier results.
