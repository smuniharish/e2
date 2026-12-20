# Lakehouse Concepts and ELT Layering

Freshness: table format features differ by format and engine version (for example Delta Lake, Apache Iceberg, Apache Hudi); verify against current documentation; last reviewed 2026-12.

## 1. Lakehouse table format concepts
| Concept | What it provides | Design implication |
|---|---|---|
| Transaction log or metadata tree | Atomic commits of file additions and removals; readers see consistent snapshots | Writers must use the format's commit protocol; never write files into the table directory by hand |
| Optimistic concurrency | Concurrent writers succeed unless they touch conflicting files | Partition or cluster so concurrent jobs write disjoint data; retry on conflict |
| Schema enforcement and evolution | Rejects mismatched writes; supports adding columns and some type widenings | Treat schema changes as contract changes; renames depend on column-id support |
| Partitioning | Directory or metadata-level pruning by column values | Partition on low-to-moderate cardinality columns used in filters (usually date); avoid partitions smaller than roughly hundreds of MB |
| Hidden or transform partitioning | Partition by derived values (day of timestamp, bucket of id) without exposing extra columns | Queries filter on the source column and still prune |
| Clustering, Z-ordering or sort orders | Co-locates related rows in files for data skipping via min/max statistics | Pick columns frequently filtered together; rewrite cost on maintenance |
| Compaction | Rewrites many small files into fewer target-sized files | Schedule for streaming and frequent-append tables |
| Deletion handling | Copy-on-write (rewrite files on update) or merge-on-read (delete files or vectors applied at read) | Copy-on-write favours reads; merge-on-read favours frequent updates but needs compaction |
| Time travel | Query or restore an earlier snapshot by version or timestamp | Useful for audits, reproducible ML training and rollback; limited by snapshot retention |
| Snapshot expiry and orphan cleanup | Removes old snapshots and unreferenced files | Required for cost control and for honouring deletion obligations; shortens time travel |

Maintenance plan per table:
1. Target file size (often in the 128 MB to 1 GB range; tune for engine and query pattern).
2. Compaction cadence driven by small-file count.
3. Snapshot retention matched to recovery, audit and privacy deletion requirements (a deleted record remains readable through time travel until old snapshots expire).
4. Statistics or clustering refresh where the engine needs it.

## 2. Partitioning decision rules
- Partition by the column most queries filter on with a range (event date) and that aligns with retention.
- Avoid high-cardinality partition keys (user id); use bucketing or clustering instead.
- Avoid over-fine time partitions for low-volume tables (hourly partitions with kilobytes each).
- Keep late-arriving data in mind: partition by event date means late events rewrite old partitions; partition by ingestion date simplifies loads but weakens pruning on event-date queries.

## 3. ELT layers
| Layer | Also called | Responsibility | Rules |
|---|---|---|---|
| Raw | Landing, bronze | Exact copy of source data plus load metadata (source, extracted_at, batch id) | Append-only or snapshot; no business logic; retained for replay subject to retention policy |
| Staged | Silver (part), cleaned | One model per source table: renaming, type casting, deduplication, standardising units and time zones | One-to-one with sources; no joins across sources |
| Intermediate | Silver (part), integration | Joins, business keys mapping, reusable building blocks | Not exposed to end users |
| Marts | Gold, presentation | Dimensional models and aggregates for a domain | Documented grain, tested, governed access |
| Serving / semantic | Metrics layer | Certified metric definitions on top of marts | Single definition per metric |

Principles:
- Each model has one owner and one reason to change.
- Every layer can be rebuilt from the layer below; raw is the replay source.
- Incremental models must be idempotent: reprocessing a period replaces that period, never appends duplicates (merge on unique key or partition overwrite).
- Tests run at every layer, with blocking tests before marts are published.

## 4. Naming conventions
| Object | Pattern | Example |
|---|---|---|
| Raw tables | `raw_<source>__<table>` or schema `raw_<source>` | `raw_shopify.orders` |
| Staged models | `stg_<source>__<entity>` | `stg_shopify__orders` |
| Intermediate | `int_<entity>__<verb or purpose>` | `int_orders__joined_payments` |
| Facts | `fct_<process>` | `fct_order_line` |
| Dimensions | `dim_<entity>` | `dim_customer` |
| Aggregates | `agg_<process>__<grain>` | `agg_orders__daily_store` |
| Columns: keys | `<entity>_key` surrogate, `<entity>_id` business key | `customer_key`, `customer_id` |
| Columns: time | `<event>_at` timestamp (UTC), `<event>_date` date | `ordered_at`, `order_date` |
| Columns: booleans | `is_` or `has_` prefix | `is_current`, `has_discount` |
| Columns: amounts | include unit or currency semantics | `net_amount_usd`, `amount_minor` |

Use lower snake case, singular entity names, and avoid abbreviations that are not universal in the business.

## 5. Model documentation template
```yaml
model: fct_order_line
description: One row per order line at the time the order was placed.
grain: order_id, line_no
owner: commerce-analytics
freshness: loaded hourly; available within 90 minutes of order placement
scd_policy: dim_customer region and segment type 2; name type 1
columns:
  - name: net_amount
    description: Line amount after discounts, before tax, in order currency.
    additivity: additive
  - name: customer_key
    description: Surrogate key of customer version valid at ordered_at; -1 when unknown.
upstream: [stg_shop__order_lines, dim_customer, dim_product, dim_date]
tests: [unique(order_id, line_no), relationships(customer_key -> dim_customer), reconciles_with(source_daily_totals)]
classification: internal; no direct identifiers
```

## 6. Warehouse versus lakehouse selection checklist
- Which engines must read the data (BI only, or also Spark, ML frameworks, streaming)?
- Are open formats required for portability or multi-engine access?
- Who will run compaction, snapshot expiry, file sizing and catalog operations?
- What are governance needs (fine-grained access, lineage) and which catalog provides them across engines?
- What concurrency of writers and readers is expected, and how does each option handle conflicts?
- What is the total cost including compute for maintenance jobs and egress?
- Can the team operate the choice 24x7, or is a managed warehouse a better fit for its size?
