# Spark Performance Tuning

Freshness: configuration names and defaults from the Apache Spark 4.3 documentation (most also apply to 3.5); vendor runtimes may change defaults. Last reviewed 2026-12.

## 1. Reading the Spark UI
Work from the outside in:
1. **Jobs tab**: find the job that dominates wall time; note whether time is spent in many short jobs (driver overhead, small files, repeated actions) or in one long job.
2. **Stages tab**: for the slowest stage, open the summary metrics table. Compare min, 25th percentile, median, 75th percentile and max for duration, shuffle read, input size and spill. Key patterns:

| Pattern | Meaning | Next step |
|---|---|---|
| Max duration much greater than median, with larger shuffle read on the slow tasks | Data skew | Section 4 |
| All tasks slow, large "Spill (Disk)" | Partitions too large for execution memory | More shuffle partitions or more memory per core |
| High "GC Time" relative to duration | Object churn or memory pressure | Smaller partitions, fewer cached objects, check UDFs |
| Long "Scheduler Delay" or "Task Deserialization Time" | Driver or closure overhead | Avoid capturing large objects in closures; broadcast them |
| Thousands of tasks each lasting milliseconds | Too many small partitions or files | Coalesce input, compact files |
| Few tasks, idle executors | Too few partitions | Raise parallelism or `maxPartitionBytes` adjustments |

3. **SQL / DataFrame tab**: the query graph shows actual rows per operator, exchange sizes and whether AQE changed the plan (`AQEShuffleRead` nodes show coalesced or skew-split partitions). Compare the initial and final plans.
4. **Executors tab**: look for uneven task counts, failed tasks, high GC and memory usage per executor; lost executors indicate OOM kills or preemption.
5. **Environment tab**: confirm the configuration you think is in effect.

For completed applications, use the history server with event logs enabled (`spark.eventLog.enabled=true`, `spark.eventLog.dir`) so analysis does not depend on a live driver.

## 2. Adaptive query execution in practice
AQE is enabled by default since 3.2 and acts at shuffle boundaries:
- **Coalescing**: starts from `spark.sql.shuffle.partitions` (200) or `spark.sql.adaptive.coalescePartitions.initialPartitionNum` and merges small partitions towards `spark.sql.adaptive.advisoryPartitionSizeInBytes` (64 MB). With `coalescePartitions.parallelismFirst=true` (default) it favours parallelism and may produce partitions smaller than the advisory size; set it to `false` on busy clusters to honour the advisory size.
- **Join conversion**: converts sort-merge joins to broadcast hash joins when a side's runtime size is below `spark.sql.adaptive.autoBroadcastJoinThreshold` (defaults to the static threshold), and can convert to shuffled hash joins when partitions are small enough.
- **Skew join**: splits a partition when it is larger than `skewedPartitionFactor` (5.0) times the median and above `skewedPartitionThresholdInBytes` (256 MB). It handles sort-merge joins; skew in aggregations or windows still needs manual remedies.

Set the initial partition count high enough that the largest stage's partitions start near the advisory size, and let AQE coalesce down.

## 3. Join strategy selection
| Strategy | Chosen when | Watch for |
|---|---|---|
| Broadcast hash join | One side below `spark.sql.autoBroadcastJoinThreshold` (10 MB) or hinted `BROADCAST` | Driver collects and serialises the side; `spark.sql.broadcastTimeout` (300 s); executor memory per copy |
| Shuffle hash join | Hinted `SHUFFLE_HASH` or selected by AQE | One side's partition must fit in memory |
| Sort-merge join | Default for large equi-joins | Two shuffles and sorts unless inputs are bucketed or already partitioned |
| Broadcast nested loop / Cartesian | No equi-join condition | Usually a bug: missing or non-equi join keys |

Tactics:
- Filter and project before joins; check `PushedFilters` in the scan node.
- For dimensions of tens to a few hundred MB, broadcasting is often faster but test memory headroom; set the hint per query rather than raising the global threshold.
- Repeated joins on the same key across jobs: write both tables bucketed by the key with the same bucket count, or rely on table-format clustering, to avoid shuffles.
- Null-heavy join keys behave like a skewed key; filter nulls before the join when semantics allow.

## 4. Data skew remedies
Diagnose: compute key frequencies (`df.groupBy(key).count().orderBy(F.desc("count")).limit(20)`) on the actual input.

Remedies, in order of preference:
1. Let AQE skew join handle sort-merge join skew; confirm it triggered in the SQL tab.
2. Broadcast the smaller side when possible: broadcast joins are immune to key skew.
3. Split heavy keys: join the top-N keys with a broadcast of the matching rows of the other side, join the rest normally, then union.
4. Salt: add a random salt `0..N-1` to the skewed side and explode the other side N times (joins), or aggregate in two phases (partial by key and salt, then final by key) for aggregations.
5. Fix upstream: skew often signals a default value (empty string, `unknown`, 0) used as a key; handle it explicitly.

## 5. Partitioning and file sizing
- **Read side**: `spark.sql.files.maxPartitionBytes` (128 MB) and `spark.sql.files.openCostInBytes` (4 MB) govern how files are packed into input partitions. Many small files cost per-file open and metadata time; compaction at the table layer is the durable fix.
- **Shuffle side**: aim for shuffle partitions of roughly 100 to 200 MB of uncompressed data; too large causes spill, too small causes scheduling overhead.
- **Write side**: files per output partition equal the number of tasks writing to it. `df.repartition("dt")` before writing a table partitioned by `dt` gives one file per date (risky if one date is huge); `spark.sql.files.maxRecordsPerFile` caps file size; table formats offer target file size settings and compaction.
- **Table partitioning**: partition by low-cardinality columns used in filters (date, region). Partitioning by high-cardinality columns creates millions of tiny files and slows planning. Iceberg hidden partitioning (`days(ts)`, `bucket(16, id)`) avoids exposing derived columns; Delta and Hudi offer clustering options.
- `coalesce(n)` merges partitions without a shuffle but also reduces upstream parallelism; use `repartition(n)` when the upstream stage must stay parallel.

## 6. Memory and OOM diagnosis
Executor memory layout (per JVM): heap (`spark.executor.memory`) minus 300 MiB reserved; `spark.memory.fraction` (0.6) of the remainder is unified execution and storage memory; the rest is user memory. Off-heap and native memory (Python workers, Arrow buffers, network buffers, RocksDB) live in `spark.executor.memoryOverhead` (and `spark.executor.pyspark.memory` if set).

| Symptom | Likely cause | Remedy |
|---|---|---|
| `java.lang.OutOfMemoryError: Java heap space` in a task | Huge partition, skew, large aggregation buffers, wide rows | Smaller partitions, fix skew, avoid `collect_list` on unbounded groups |
| Container killed for exceeding memory limits | Native memory beyond overhead (PySpark, Arrow, compression) | Raise `memoryOverhead`, fewer cores per executor, smaller Arrow batches |
| Driver OOM | `collect`, `toPandas`, broadcast build, too many file splits or tasks | Write results instead; reduce broadcast size; compact files |
| `FetchFailedException` or lost shuffle files | Executor died holding shuffle output | Investigate the executor death; enable external shuffle service or decommissioning |
| Excessive spill without OOM | Execution memory per task too small | More memory per core or more partitions |

Executor sizing heuristic: 4 to 5 cores per executor balances throughput and GC; memory per core from the peak execution memory observed plus headroom; leave capacity on each node for the OS and daemons.

## 7. Caching
- Cache only data reused by multiple actions in the same application, after the expensive part of the lineage and after filtering.
- `MEMORY_AND_DISK` avoids recomputation when memory is short; serialised levels save memory at CPU cost. Kryo serialisation is faster and more compact for RDD and cached object data; register classes.
- `unpersist()` when done; check the Storage tab for fraction cached and evictions.
- For reuse across applications, write to a table instead of caching.
- `checkpoint()` (or `localCheckpoint()`) truncates very long lineages in iterative algorithms.

## 8. Python specifics
- Built-in functions run in the JVM; Python UDFs serialise rows to Python workers. Prefer built-ins, then vectorised (Arrow-based) pandas UDFs, then plain UDFs.
- `spark.sql.execution.arrow.pyspark.enabled=true` speeds `toPandas` and `createDataFrame` from pandas; still bounded by driver memory.
- Avoid `df.count()` or `df.rdd.isEmpty()` merely for logging on large DataFrames: each is a full job.

## 9. Cost levers
- Cost per run = cluster cost per hour x wall time; measure CPU utilisation from executor metrics; idle executors from over-provisioning or skew waste money.
- Dynamic allocation (`spark.dynamicAllocation.enabled` with shuffle tracking or an external shuffle service) releases idle executors.
- Spot or preemptible capacity suits executors for fault-tolerant batch stages; keep drivers on on-demand capacity and enable graceful decommissioning where supported.
- Columnar formats with pruning and pushdown reduce bytes read, which dominates cost on object storage.
- Avoid recomputation: an action per debug print, or reading the same source repeatedly, multiplies cost.

## 10. Worked example
Job: daily join of 2 TB `events` with 400 MB `accounts`, then aggregate by `account_id`; runtime 95 minutes, SLA 30 minutes.
1. SQL tab: sort-merge join; the join stage max task 41 minutes against a median of 50 seconds; shuffle read on the slowest task 38 GB.
2. Key frequency: `account_id = 0` (anonymous) holds 22 percent of events.
3. Changes: filter `account_id = 0` into a separate path that needs no join; hint `BROADCAST(accounts)` after confirming executor headroom for the 400 MB table; raise `spark.sql.adaptive.advisoryPartitionSizeInBytes` to 128 MB.
4. Result: join stage max task 70 seconds; runtime 22 minutes; spill eliminated; cost per run reduced roughly in proportion to runtime. Record these metrics with the change.

## 11. Baseline settings and salting snippets
Settings to review against the running version rather than copy (Spark 4.x names; defaults confirmed against the 4.3 SQL performance tuning page):
```properties
spark.sql.adaptive.enabled=true                         # default since 3.2
spark.sql.adaptive.coalescePartitions.enabled=true
spark.sql.adaptive.advisoryPartitionSizeInBytes=64m     # default; raise for large jobs
spark.sql.adaptive.skewJoin.enabled=true                # factor 5.0, threshold 256 MB by default
spark.sql.shuffle.partitions=200                        # initial count; AQE coalesces it
spark.sql.files.maxPartitionBytes=128m
spark.sql.autoBroadcastJoinThreshold=10m                # -1 disables automatic broadcast
```

Two-phase salted aggregation when AQE skew handling does not apply (it only splits sort-merge join partitions):
```python
salted = events.withColumn("salt", (F.rand() * 16).cast("int"))
partial = salted.groupBy("key", "salt").agg(F.sum("v").alias("v"))
result = partial.groupBy("key").agg(F.sum("v").alias("v"))
```

Salting versus AQE: prefer AQE skew join for sort-merge joins because it needs no code change and adapts to each run; salt only when the skew sits in an aggregation, window or non-sort-merge join, or when AQE demonstrably did not split the partition (check the SQL tab). Salting multiplies the other side of a join by the salt count and adds a second aggregation, so choose the smallest salt that brings the slowest task near the median, and remove it when the data no longer needs it.

## 12. Packaging, inputs and correctness safeguards
- **Should:** Build application artefacts with Spark and Hadoop marked as `provided` dependencies, because the cluster manager supplies them at run time; bundling them risks version clashes with the cluster.
- **Should:** Leave `master` and deployment settings out of application code and supply them through `spark-submit` or the platform job definition, so the same artefact runs locally, in test and on the cluster.
- **Should:** Supply an explicit schema (`StructType` or a DDL string) when reading JSON, CSV or other semi-structured input in production. Schema inference costs an extra pass over the data and silently changes column types when a new file differs; with an explicit schema, choose the parse mode (`PERMISSIVE` with a corrupt-record column, `DROPMALFORMED` or `FAILFAST`) deliberately and count rejected records.
- **Broadcast thresholds and Cartesian products:** `spark.sql.autoBroadcastJoinThreshold` (10 MB) governs automatic broadcast and `-1` disables it; a `BROADCAST` hint overrides the threshold, so size the hinted side first. A join without an equi-join key becomes a nested-loop or Cartesian plan; treat `CartesianProduct` or `BroadcastNestedLoopJoin` in the plan as a defect unless the cross join is intended, and write intended ones with an explicit `crossJoin` and a comment on the expected row count.
- **Never collapse large data to one partition:** `coalesce(1)` or `repartition(1)` funnels the whole dataset through one task (and `coalesce(1)` can also shrink the upstream stage to one task). Write many files and compact at the table layer, or reduce to a small aggregate before producing a single file.
- **Accumulators are not exact counters:** Spark applies accumulator updates made inside actions once per task, but updates made inside transformations can be applied again when a task or stage is re-executed. Do not use accumulators for exact error or record counts; count with a DataFrame aggregation written to output, and use accumulators only for approximate diagnostics.
- **Inspect the physical plan before expensive runs:** run `explain("formatted")` on the final DataFrame and check scan pushdown, join strategies, exchange count and any Python UDF boundary before launching a run over production-sized data.
- **Dynamic allocation:** it is off by default and needs either the external shuffle service (`spark.shuffle.service.enabled`) or shuffle tracking (`spark.dynamicAllocation.shuffleTracking.enabled`) so executors can be removed without losing shuffle files. Set minimum, initial and maximum executors from measured demand and the cluster's fair share.
- **Bounded backlog runs:** use `Trigger.AvailableNow` for "process what is there, then stop" jobs; `Trigger.Once` has been deprecated since 3.4 and processes the whole backlog in a single batch.
