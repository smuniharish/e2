# Ingestion, Processing and Governance Patterns

Freshness: engine configuration names (for example Spark adaptive execution settings) change between versions; verify against current documentation; last reviewed 2026-12.

## 1. Ingestion patterns
| Pattern | How it works | Strengths | Risks and controls |
|---|---|---|---|
| Full snapshot extract | Copy the whole source table each run | Simple, captures deletes | Cost grows with table size; load into a dated partition and diff if history is needed |
| Incremental by watermark column | `WHERE updated_at > last_watermark` | Cheap | Misses deletes and rows whose `updated_at` is not maintained; overlap the window (for example minus 10 minutes) and deduplicate; store the watermark only after a successful load |
| Incremental by monotonically increasing id | `WHERE id > last_id` | Cheap for append-only tables | Misses updates; gaps from in-flight transactions can be skipped if ids commit out of order |
| Change data capture | Read the database log | Captures inserts, updates and deletes in commit order with low source load | Operational complexity, slot or log retention on the source; see `stream-processing` |
| API pull | Paginated calls with cursors | Works for SaaS sources | Rate limits, pagination drift when data changes mid-scan, partial failures; checkpoint cursors, respect `Retry-After`, record request windows |
| Event push / webhook | Source sends events | Low latency | At-least-once delivery, missing events on receiver downtime; verify signatures, persist before acknowledging, reconcile periodically with a pull |
| File drop | Files arrive in object storage or SFTP | Common for partners | Partial files, duplicates, renamed resends; require manifests or completion markers, checksum, idempotent processing keyed by file name plus hash |

General rules:
- Land raw data unchanged with load metadata (source, extraction window, batch id, file hash) before transforming.
- Make every load restartable from a recorded position (watermark, cursor, offset, file list).
- Reconcile counts or control totals with the source where the source can provide them.

## 2. Batch versus streaming selection
| Question | Points to batch | Points to streaming |
|---|---|---|
| What action depends on freshness? | Human reporting, daily decisions | Automated actions within seconds or minutes (fraud block, inventory reservation) |
| Is completeness required before publishing? | Yes, results must be final | Revisable results acceptable |
| Volume and pattern | Large periodic recomputation | Continuous, per-key incremental updates |
| Team capacity | No 24x7 streaming operations | Streaming platform and on-call exist |
| Cost | Pay per run; can use spot or off-peak capacity | Always-on compute |

Micro-batch (every few minutes) often meets "near real time" needs with batch simplicity. Hybrid designs stream for freshness and run batch reconciliation to correct results.

## 3. ETL versus ELT
| Aspect | ETL (transform before load) | ELT (load raw, transform in the warehouse or lakehouse) |
|---|---|---|
| Where logic runs | External engine or service | Target engine, usually SQL |
| Replay | Requires re-extract unless raw is kept elsewhere | Raw retained; rebuild by rerunning transformations |
| Sensitive data | Can mask or drop before landing | Raw lands in the platform; needs strong controls on raw layer |
| Best for | Heavy non-SQL transforms, strict data minimisation, constrained targets | Analytics platforms with elastic compute, SQL-skilled teams, frequent logic changes |

Data minimisation can override convenience: if a field must never be stored, filter it during extraction even in an ELT design.

## 4. Distributed processing basics
- **Partitioning**: data split into chunks processed in parallel; task count follows partition count. Too few partitions underuse the cluster; too many create scheduling overhead and small output files.
- **Shuffle**: redistributing data by key for joins, aggregations and window functions; it involves disk and network I/O and is usually the dominant cost. Minimise shuffles by filtering and projecting early, pre-aggregating, and reusing partitioning.
- **Join strategies**: broadcast the small side when it fits comfortably in executor memory; otherwise sort-merge or shuffle-hash join on the key.
- **Skew**: a few keys hold most rows, so one task runs far longer than the rest. Detect via task duration and input size percentiles. Fixes: adaptive skew-join handling where the engine supports it, salting the hot key (append a random suffix 0..N-1 on the large side and replicate the small side N times), separate processing of hot keys, or pre-aggregation.
- **Spill and memory**: wide aggregations and joins spill to disk when memory is short; tune partition sizes before raising memory.
- **Small files**: many tiny outputs slow later reads and metadata operations; coalesce or repartition before writing and compact tables.
- **Predicate and projection pushdown**: columnar formats (Parquet, ORC) and table statistics let engines skip data; keep filters on raw columns, not wrapped in functions.

Spark example (verify settings for your version; adaptive execution is enabled by default in recent versions):
```python
spark.conf.set("spark.sql.adaptive.enabled", "true")
spark.conf.set("spark.sql.adaptive.skewJoin.enabled", "true")

from pyspark.sql import functions as F
small = spark.table("dim_store")
large = spark.table("fct_sales").where(F.col("sale_date") == "2026-12-19")
joined = large.join(F.broadcast(small), "store_id")         # avoid shuffling the large side
(joined.repartition("sale_date")
       .write.mode("overwrite")
       .option("partitionOverwriteMode", "dynamic")
       .insertInto("mart.sales_by_store"))                   # replaces only the written partition
```

Salting sketch for a skewed join key:
```python
N = 16
large_salted = large.withColumn("salt", (F.rand() * N).cast("int"))
small_salted = small.crossJoin(spark.range(N).withColumnRenamed("id", "salt"))
result = large_salted.join(small_salted, ["store_id", "salt"]).drop("salt")
```

## 5. Governance and lineage
| Control | Practice |
|---|---|
| Ownership | Every dataset has an owning team, support channel and contract (`data-quality-engineering`) |
| Classification | Tag datasets and columns (public, internal, confidential, personal, special category); propagate tags through lineage |
| Access | Role-based or attribute-based access at the catalog; least privilege for pipelines; separate raw-layer access from marts |
| Minimisation and purpose | Collect only fields with a documented purpose; drop or tokenise direct identifiers early |
| Retention and deletion | Retention per dataset; deletion requests propagate to derived tables, backups policy and lakehouse snapshots |
| Lineage | Emit lineage from orchestrator and transformation tools; column-level where feasible |
| Audit | Log access to sensitive datasets; review periodically |
| Cost | Tag compute and storage by dataset and owner; monitor per-pipeline cost trends |

Lineage uses: impact analysis before schema changes, root-cause tracing for data incidents, demonstrating where personal data flows for privacy reviews, and identifying unused datasets for retirement.

## 6. Pipeline health signals
| Signal | Measure |
|---|---|
| Freshness | Age of newest available data versus SLA, per dataset |
| Completeness | Rows or partitions present versus expected |
| Correctness | Check pass rate; golden data comparisons |
| Run health | Success rate, retries, duration versus baseline |
| Throughput and lag | Records per second; consumer lag for streams |
| Cost | Compute and storage per run and per dataset |
