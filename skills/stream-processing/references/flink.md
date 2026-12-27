# Apache Flink

Freshness: Apache Flink 2.4 stable documentation (configuration keys use the 2.x names; 1.x used older `state.backend` and `execution.checkpointing.*` variants for some keys) and the Flink Kafka connector; last reviewed 2026-12. Generic event-time, window and delivery theory is in the other references of this skill; this file covers Flink-specific mechanics.

## 1. State backends
| Backend | Where state lives | Snapshots | Use |
|---|---|---|---|
| `HashMapStateBackend` (`state.backend.type: hashmap`) | Java objects on the TaskManager heap | Full snapshots only | Small to medium state, lowest latency; size limited by heap and GC |
| `EmbeddedRocksDBStateBackend` (`state.backend.type: rocksdb`) | Serialised in local RocksDB (managed memory plus local disk) | Full or incremental (`execution.checkpointing.incremental: true`) | Large state, long windows, many keys |
| `ForStStateBackend` | Disaggregated: SST files on remote storage with local cache | Incremental | Experimental in 2.x; not yet for critical production use |

RocksDB notes:
- Every state access serialises and deserialises; mutable objects returned by state reads are copies, so write them back after changing them.
- `state.backend.rocksdb.memory.managed: true` (default) bounds RocksDB memory per slot from Flink managed memory (`taskmanager.memory.managed.fraction`); container OOM kills usually mean managed memory or JVM overhead is undersized, not the heap.
- Local disk speed matters: put RocksDB working directories on local SSD, not network volumes.
- Incremental checkpoints upload only new SST files; checkpoint size in the UI reflects the delta, while full state size is reported separately.

## 2. Checkpoints versus savepoints
Checkpoints are Flink-owned, automatic and optimised for recovery; savepoints are user-owned, triggered manually and meant for upgrades, rescaling, migration and backups.

Enable and bound checkpoints (disabled by default):
```java
env.enableCheckpointing(60_000);                       // interval
CheckpointConfig cc = env.getCheckpointConfig();
cc.setMinPauseBetweenCheckpoints(30_000);              // guarantees progress between checkpoints
cc.setCheckpointTimeout(10 * 60_000);
cc.setTolerableCheckpointFailureNumber(3);             // default 0: one failure fails the job
```
```yaml
execution.checkpointing.dir: s3://flink/checkpoints/orders-enricher
execution.checkpointing.externalized-checkpoint-retention: RETAIN_ON_CANCELLATION
```

Snapshot capability (from the Flink checkpoints-versus-savepoints documentation):
| Operation | Canonical savepoint | Native savepoint | Aligned checkpoint | Unaligned checkpoint |
|---|---|---|---|---|
| Change state backend | Yes | No | No | No |
| Flink minor version upgrade | Yes | Yes | Yes | No |
| Arbitrary job upgrade (new operators, changed graph) | Yes | Yes | Yes | No |
| Rescale | Yes | Yes | Yes | Yes |
| State schema evolution | Yes | Not guaranteed | Not guaranteed | Not guaranteed |

Canonical savepoints use a backend-independent format and are slower to take; native savepoints (since 1.15) use the backend's format and are fast for large RocksDB state but cannot switch backends.

## 3. Savepoint operations
```bash
flink savepoint $JOB_ID s3://flink/savepoints/orders-enricher            # canonical (default)
flink savepoint --type native $JOB_ID s3://flink/savepoints/orders-enricher
flink stop --savepointPath s3://flink/savepoints/orders-enricher $JOB_ID  # savepoint then graceful stop
flink run -s s3://flink/savepoints/orders-enricher/savepoint-abc123 -claimMode NO_CLAIM orders-enricher.jar
```
- `flink stop` takes a savepoint and stops sources cleanly; `--drain` additionally emits `MAX_WATERMARK`, firing all event-time timers and windows. Use `--drain` only when the job is being terminated permanently, because the restored job would otherwise see windows already closed.
- `flink cancel` stops without a savepoint; recovery then relies on retained checkpoints.
- Claim modes on restore: `NO_CLAIM` (default) leaves the snapshot owned by the user and forces a fresh full checkpoint; `CLAIM` lets Flink own and eventually delete it.
- `--allowNonRestoredState` permits dropping state for operators removed from the job; without it, a missing operator aborts the restore, which is a useful safety net. In Flink SQL, `execution.state-recovery.ignore-unclaimed-state` is the equivalent, and `STOP JOB '<id>' WITH SAVEPOINT` stops with a savepoint.

## 4. Operator UIDs and state compatibility
- Assign a stable `uid("...")` to every stateful operator and every source and sink. Default ids are derived from the job topology, so inserting an operator or chaining change can orphan state.
- If a job already runs without explicit uids, `setUidHash` maps a new operator to the old generated hash as a migration aid; then set explicit uids at the next savepoint.
- Keep `uid` values in code review checklists; changing one is equivalent to deleting that operator's state.
- State schema evolution is supported for POJO and Avro types under documented rules (add or remove fields; no type changes of existing fields). Kryo-serialised types are not evolvable; register explicit serializers or use POJOs and Avro for long-lived state.
- Maximum parallelism defines the number of key groups. Changing it after state exists breaks keyed state restoration, so set `pipeline.max-parallelism` explicitly (headroom for growth) before the first production deploy.

## 5. Rescaling
1. Take a savepoint (or use a retained checkpoint; all snapshot types support rescaling).
2. Restart with the new parallelism (`-p` or `parallelism.default`), keeping max parallelism unchanged.
3. Verify keyed state redistributed: per-subtask state sizes should be roughly even; skew indicates hot keys rather than parallelism.
The adaptive scheduler and reactive mode can rescale automatically on resource changes; check their constraints (for example streaming-only, deployment mode) for the target version.

## 6. Exactly-once with two-phase commit sinks
Flink's end-to-end exactly-once relies on transactional sinks that pre-commit on checkpoint barrier and commit when the checkpoint completes.

Kafka sink:
```java
KafkaSink<Order> sink = KafkaSink.<Order>builder()
    .setBootstrapServers(bootstrap)
    .setRecordSerializer(serializer)
    .setDeliveryGuarantee(DeliveryGuarantee.EXACTLY_ONCE)
    .setTransactionalIdPrefix("orders-enricher")          // unique per job across the cluster
    .setProperty("transaction.timeout.ms", "900000")
    .build();
```
- `transaction.timeout.ms` must exceed the maximum checkpoint duration plus maximum restart time; otherwise the broker aborts transactions Flink later tries to commit, losing data. The broker caps it with `transaction.max.timeout.ms` (15 minutes by default); raise the broker setting when checkpoints or recoveries can take longer.
- Output becomes visible only at checkpoint completion, so end-to-end latency for `read_committed` consumers is at least the checkpoint interval.
- Two jobs sharing a transactional id prefix fence each other's transactions.
- File sinks (`FileSink`) commit part files on checkpoint completion; in-progress files are invisible to downstream readers until then. Bulk formats roll on every checkpoint, so checkpoint interval drives file size.
- JDBC and other non-transactional sinks are at-least-once; make writes idempotent (upsert by key).

## 7. Watermarks and idleness
```java
WatermarkStrategy.<Order>forBoundedOutOfOrderness(Duration.ofSeconds(30))
    .withTimestampAssigner((o, ts) -> o.eventTimeMillis())
    .withIdleness(Duration.ofMinutes(2))
    .withWatermarkAlignment("orders", Duration.ofSeconds(20), Duration.ofSeconds(1));
```
- Generate watermarks in the source (`fromSource(source, strategy, name)`) so they are per split or partition; generating them after a shuffle mixes partitions and produces poor watermarks.
- An operator's watermark is the minimum over its inputs; a Kafka partition with no data holds back the whole job until `withIdleness` marks it idle (checked at `pipeline.auto-watermark-interval`). Idleness trades correctness for progress: records arriving on an idle partition after the watermark moved on can be late.
- Watermark alignment (FLIP-27 sources only) pauses splits that are too far ahead, preventing unbounded state growth when one partition races ahead during catch-up.
- Inspect current watermarks per subtask in the web UI (Watermarks tab) or via the `currentInputWatermark` metric; a watermark stuck at `Long.MIN_VALUE` means a subtask never received data or timestamps.
- Late events: `allowedLateness` on windows keeps state longer and refires; `sideOutputLateData` captures anything later for correction.

## 8. Event-time windows in Flink
- Tumbling, sliding and session windows with event-time assigners; session windows merge, so they require mergeable triggers and state.
- Prefer incremental aggregation (`reduce` or `aggregate`) over `process` with full window buffering; combine `aggregate` with a `ProcessWindowFunction` when window metadata is needed.
- Sliding windows with small slide relative to size duplicate each element into many windows; consider tumbling pre-aggregation plus a downstream combination.
- Flink SQL window table-valued functions (`TUMBLE`, `HOP`, `CUMULATE`, `SESSION`) express the same semantics with the planner managing state.
- Set state TTL for non-windowed keyed state that should expire (for example deduplication sets).

## 9. Backpressure diagnosis
Per subtask metrics: `backPressuredTimeMsPerSecond`, `idleTimeMsPerSecond` and `busyTimeMsPerSecond` add up to about 1000. The web UI classifies backpressure as OK (0 to 10 percent), LOW (10 to 50 percent) and HIGH (above 50 percent).

Procedure:
1. Find the first operator in the pipeline (from the sink backwards) that is busy (high `busyTimeMsPerSecond`) and not backpressured; operators upstream of it are backpressured because of it.
2. Check that operator for: data skew (uneven records per subtask), expensive per-record work, external calls (use async I/O), RocksDB state access, or GC.
3. If the sink is the busy operator, the external system is the bottleneck.
4. Remedies: fix skew, increase parallelism of the bottleneck, use `AsyncDataStream` for external lookups, tune RocksDB, or reduce state access.

Checkpoints under backpressure: aligned checkpoint barriers queue behind buffered data, so checkpoints slow or time out. Mitigations:
- Unaligned checkpoints (`execution.checkpointing.unaligned.enabled: true`, exactly-once mode with one concurrent checkpoint) let barriers overtake in-flight data at the cost of larger snapshots and the restore limits in section 2. `execution.checkpointing.aligned-checkpoint-timeout` starts aligned and switches to unaligned after a timeout.
- Buffer debloating (`taskmanager.network.memory.buffer-debloat.enabled: true`) reduces in-flight data so aligned barriers move faster.

## 10. Upgrades
Flink version upgrade:
1. Read release notes for every minor version crossed; check connector versions released for the target Flink version (connectors are versioned separately).
2. Ensure all stateful operators have uids and the latest snapshot is a savepoint or aligned checkpoint (not unaligned).
3. `flink stop --savepointPath ...` on the old version without `--drain`.
4. Start the job on the new version from the savepoint; keep the old savepoint until the new job has completed several checkpoints and outputs are verified.
5. Major versions (1.x to 2.x) removed deprecated APIs and changed configuration names and state compatibility in places; treat them as migrations with a rehearsal on a copy of production state.

Job upgrade (code change): savepoint, deploy new code with identical uids for retained state, restore, verify outputs and checkpoint health; use `--allowNonRestoredState` only for deliberately removed operators.
