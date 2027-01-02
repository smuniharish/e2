# Structured Streaming and Table Formats

Freshness: Apache Spark 4.3 Structured Streaming guide, Delta Lake and Apache Iceberg documentation as of 2026-12. Generic event-time and delivery theory is in `stream-processing`; this file covers Spark-specific mechanics.

## 1. Checkpoints
A checkpoint directory holds the offsets log (what each batch will read), the commits log (which batches completed), source and sink metadata, and state store files. Rules:
- One checkpoint per query, on durable storage (HDFS or object storage with consistent listing), writable only by that query's identity.
- Never share a checkpoint between two running queries or copy it between unrelated queries.
- The offsets log is written before a batch runs and the commits log after the sink succeeds; on restart, an uncommitted batch is re-run with the same offsets, which is why sinks must be idempotent or transactional.
- Settings fixed at first start cannot change for an existing checkpoint, notably `spark.sql.shuffle.partitions` (it sets the number of state partitions), the state store provider class and `spark.sql.streaming.multipleWatermarkPolicy`.

### Changes allowed between restarts (summary of the recovery semantics guide)
| Change | Allowed with same checkpoint |
|---|---|
| Rate limits (`maxOffsetsPerTrigger`), trigger interval | Yes |
| Adding filters or projections on stateless parts | Generally yes |
| Changing the input sources (number or type) | No |
| Changing a Kafka subscription to different topics | Results unpredictable; treat as no |
| Changing grouping keys, aggregations or join types of stateful operators | No: state schema changes |
| Changing the output sink type | Only certain combinations (for example file to Kafka); check the guide |

When a change is not allowed, start a new checkpoint and define the starting point explicitly (`startingOffsets` or a backfill), accepting reprocessing or a gap only by decision.

## 2. Watermarks and stateful operators
```python
agg = (events
    .withWatermark("event_time", "15 minutes")
    .groupBy(F.window("event_time", "5 minutes"), "store_id")
    .agg(F.count("*").alias("n")))
```
- Every stateful operator (aggregations, deduplication, stream-stream joins, `transformWithState` or the older `flatMapGroupsWithState`) needs a watermark or explicit timeout to bound state.
- The watermark is max event time seen minus the delay, computed per micro-batch and applied in the next batch. With multiple input streams the global watermark is the minimum by default (`multipleWatermarkPolicy=min`).
- Stream-stream joins need watermarks on both sides and an event-time range condition so state can be dropped; outer joins emit unmatched rows only after the watermark passes.
- `dropDuplicates` with the event-time column plus id and a watermark bounds deduplication state; `dropDuplicatesWithinWatermark` deduplicates by id within the watermark delay even if event times differ.
- Since Spark 4.0, `transformWithState` is the recommended API for arbitrary stateful processing (timers, TTL, multiple state variables).

### Output modes
| Mode | Emits | Works with | State |
|---|---|---|---|
| Append | Only finalised rows (after the watermark passes the window end) | Aggregations with watermark, stateless queries, joins | Bounded by watermark |
| Update | Rows changed in this batch | Aggregations; sinks that upsert | Bounded by watermark |
| Complete | Entire result table every batch | Aggregations only | Never dropped |

Append mode with windowed aggregation adds latency equal to window length plus watermark delay; choose update mode with an upserting sink when earlier results are needed.

## 3. State stores
- The default HDFS-backed provider keeps state in executor JVM memory and checkpoints deltas; large state increases GC pressure.
- The RocksDB provider (`spark.sql.streaming.stateStore.providerClass=org.apache.spark.sql.execution.streaming.state.RocksDBStateStoreProvider`) keeps state in native memory and local disk; use it for large state. `spark.sql.streaming.stateStore.rocksdb.changelogCheckpointing.enabled=true` (default false) reduces checkpoint latency by uploading changelogs instead of full snapshots.
- The provider can only be chosen when the checkpoint is created.
- Monitor `stateOperators` in query progress: `numRowsTotal`, `memoryUsedBytes`, `numRowsDroppedByWatermark` (late data dropped) and custom RocksDB metrics.
- The state data source (`spark.read.format("statestore")`) in recent versions allows reading state from a checkpoint for debugging; confirm availability in your version.

## 4. Kafka source and rate control
| Option | Use |
|---|---|
| `subscribe` / `subscribePattern` / `assign` | Topic selection; fixed per checkpoint |
| `startingOffsets` | Only applies to a new checkpoint (`earliest`, `latest` or JSON per partition) |
| `maxOffsetsPerTrigger` | Upper bound on records per micro-batch; protects against backlog spikes |
| `minOffsetsPerTrigger` with `maxTriggerDelay` | Wait for a minimum batch size, bounded in time |
| `minPartitions` | Split Kafka partitions into more Spark tasks for parallelism |
| `failOnDataLoss` | Default `true`: fail when offsets were deleted by retention or topics removed. Set `false` only with a recorded decision and alerting, as it silently skips data |

Spark tracks Kafka offsets in its checkpoint, not in consumer-group commits; external lag tools that read group offsets do not see Spark progress unless configured otherwise. Monitor lag from the Kafka source metrics in query progress (offsets behind latest) instead.

## 5. Sinks and exactly-once
- **File sink** and table-format sinks (Delta, Iceberg, Hudi) are exactly-once with a replayable source: commits are tied to batch ids recorded in the sink's metadata.
- **Kafka sink** is at-least-once: a retried batch can write duplicates. Include an idempotency key and deduplicate downstream.
- **`foreachBatch`** gives the batch DataFrame and `batchId`; it is at-least-once. Make it idempotent: `MERGE` on a business key, overwrite a partition derived from the batch, or record `batchId` in the target transactionally and skip batches already applied. Delta supports `txnAppId` and `txnVersion` write options for idempotent writes from `foreachBatch`.
- Writing to several sinks inside one `foreachBatch` is not atomic across them; persist the batch DataFrame (`batch_df.persist()`) to avoid recomputing the source for each write, and unpersist at the end.
- **`foreach`** (per-row writer) is at-least-once; use only for sinks with idempotent upserts.

Idempotent streaming upsert with `foreachBatch` (Delta example; `parse` stands for the project's deserialiser):
```python
def upsert(batch_df, batch_id):
    (target.alias("t").merge(batch_df.dropDuplicates(["order_id"]).alias("s"), "t.order_id = s.order_id")
        .whenMatchedUpdateAll().whenNotMatchedInsertAll().execute())

(spark.readStream.format("kafka").option("subscribe", "orders.v1")
    .option("maxOffsetsPerTrigger", 200000).load()
    .select(parse("value").alias("o")).select("o.*")
    .writeStream.foreachBatch(upsert)
    .option("checkpointLocation", "s3://lake/checkpoints/orders_upsert")
    .trigger(processingTime="1 minute").start())
```

## 6. Triggers and operations
- `processingTime` triggers run micro-batches at fixed intervals; if a batch overruns, the next starts immediately. Sustained overrun means the query is falling behind.
- `Trigger.AvailableNow` processes all available data in possibly multiple batches, respecting rate limits, then stops; it replaces deprecated `Trigger.Once` for scheduled incremental jobs.
- Real-time mode (introduced in Spark 4.1.0 for stateless queries; Spark 4.3.0 adds deduplication, streaming aggregation and JVM `transformWithState`, while stream-stream joins and `flatMapGroupsWithState` remain unsupported) runs one long-running task per input partition, so it needs a core per source partition; stateful real-time queries default to the RocksDB state store with checkpoint format v2, and the trigger duration is a checkpoint interval rather than a latency target. Verify maturity and constraints in the documentation for your version before adopting.
- Monitor with a `StreamingQueryListener` or `query.lastProgress`: `inputRowsPerSecond` against `processedRowsPerSecond`, `batchDuration`, `durationMs` breakdown and watermark.
- Graceful shutdown: call `query.stop()` and wait; killing the driver mid-batch is safe for correctness with idempotent sinks but wastes the batch.

## 7. Table-format maintenance
| Concern | Delta Lake | Iceberg | Hudi |
|---|---|---|---|
| Compaction | `OPTIMIZE` | `rewrite_data_files` procedure | Clustering and compaction services |
| Old file removal | `VACUUM` (7-day default retention) | `expire_snapshots`, `remove_orphan_files` | Cleaner service |
| Time travel | `VERSION AS OF`, `TIMESTAMP AS OF` | `VERSION AS OF` (snapshot, branch or tag), `TIMESTAMP AS OF` | Point-in-time queries by commit instant |

### Delta Lake
```sql
OPTIMIZE sales.orders WHERE order_date >= '2026-12-01';   -- compact recent partitions
VACUUM sales.orders RETAIN 168 HOURS;                     -- default retention is 7 days
DESCRIBE HISTORY sales.orders;                            -- audit commits and operations
SELECT * FROM sales.orders VERSION AS OF 412;
SELECT * FROM sales.orders TIMESTAMP AS OF '2026-12-20';
```
- `VACUUM` is not automatic; it deletes files no longer referenced by versions inside the retention window. Shorter retention breaks time travel and can break concurrent readers and streaming queries that are behind. Keep `spark.databricks.delta.retentionDurationCheck.enabled` at its default (true).
- Concurrent writers use optimistic concurrency; conflicting operations fail and must be retried. On object stores without atomic put-if-absent semantics, multi-cluster writes need a supported log store configuration.

### Apache Iceberg
```sql
CALL lake.system.rewrite_data_files(table => 'sales.orders', where => 'order_date >= "2026-12-01"');
CALL lake.system.rewrite_manifests('sales.orders');
CALL lake.system.expire_snapshots(table => 'sales.orders', older_than => TIMESTAMP '2026-12-13 00:00:00', retain_last => 20);
CALL lake.system.remove_orphan_files(table => 'sales.orders', dry_run => true);
SELECT * FROM lake.sales.orders VERSION AS OF 'audit-2026-12';   -- snapshot id, branch or tag
```
- Expire snapshots regularly; snapshots pin data files and manifests and grow metadata.
- Run orphan file removal with a dry run first and an `older_than` margin longer than any in-flight write, or it may delete files from uncommitted writes.
- Tags retain specific snapshots (audits, model training sets) independent of expiry.
- Partition evolution changes the spec for new data without rewriting old data; queries keep working across specs.

### Apache Hudi
Copy-on-write tables rewrite files on update (simpler reads, costlier writes); merge-on-read tables append log files and compact later (cheaper writes, reads merge until compaction). Cleaning, compaction and clustering run as table services inline or asynchronously; schedule and monitor them like other maintenance.

## 8. Testing pipelines
- Unit-test transformations as functions from DataFrame to DataFrame with small, explicit inputs; compare with `pyspark.testing.assertDataFrameEqual` (3.5+) or equivalent, specifying whether row order matters.
- Test streaming logic with `MemoryStream` (Scala) or by feeding files to a temporary directory source, using `Trigger.AvailableNow` and asserting the sink contents after each step, including late and duplicate events.
- Contract tests: schema of inputs and outputs, nullability and key uniqueness.
- Reconciliation in production: counts and sums per partition compared with the source; alert on deviation.
- Restart tests: kill the query between batches and mid-batch, restart from the checkpoint, assert no gaps and no duplicate effects.
- Upgrade tests: replay a fixed input on the old and new Spark versions and diff outputs; Spark 4.0 ANSI mode commonly surfaces casting and overflow errors that were silent before.

## 9. Data correctness checklist
- Deterministic transformations (no `current_timestamp()` or `rand()` in output columns that must be reproducible, unless recorded).
- Explicit time zones (`spark.sql.session.timeZone`) for timestamp parsing and partition derivation.
- Late-data policy documented: watermark delay, metric `numRowsDroppedByWatermark` monitored, and a correction path (batch restatement) defined.
- Idempotent writes for reruns and retries; partition overwrite mode chosen deliberately (`spark.sql.sources.partitionOverwriteMode=dynamic` overwrites only partitions present in the output).
