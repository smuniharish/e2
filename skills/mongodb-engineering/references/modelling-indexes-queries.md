# Modelling, Indexes and Query Performance in MongoDB

Freshness: verify against the MongoDB manual and release notes for your server version and FCV; last reviewed 2026-12 against the 9.0 documentation.

## 1. Modelling from access patterns

### Worksheet
Write one row per operation before choosing a shape:

| Operation | Frequency | Latency target | Fields read | Fields written | Cardinality of child data |
|---|---|---|---|---|---|
| Show order with lines | 3,000/s | 20 ms p95 | order, lines, customer name | - | 1-50 lines |
| Add line to order | 200/s | 50 ms | - | lines | bounded by cart limit |
| Customer order history | 50/s | 100 ms | order summary | - | unbounded over years |

Rows with bounded children read together point to embedding; unbounded or independently queried children point to a separate collection.

### Size arithmetic
Estimate the worst case, not the average: `max_children * avg_child_bytes + parent_bytes`. A line item of about 300 bytes with a cap of 200 lines stays under 70 KB, comfortably within 16 MiB. An activity array growing by 50 events of 400 bytes per day reaches about 7 MB after a year and keeps growing: model it as a child collection or buckets. Measure real sizes:
```javascript
db.orders.aggregate([
  { $sample: { size: 10000 } },
  { $project: { s: { $bsonSize: "$$ROOT" }, n: { $size: { $ifNull: ["$lines", []] } } } },
  { $group: { _id: null, maxBytes: { $max: "$s" }, avgBytes: { $avg: "$s" }, maxLines: { $max: "$n" } } }
]);
```

### Patterns
| Pattern | Shape | Use when | Watch |
|---|---|---|---|
| Bucket | One document per entity per time window (`{sensor, hour, readings: [...] , count}`) | High-rate time-ordered writes read by window | Cap readings per bucket; consider time series collections |
| Subset | Latest N children embedded, full set in child collection | Page shows a preview of a large set | Two writes per change; keep them idempotent |
| Computed | Pre-aggregated counters or totals updated with `$inc` | Read-heavy totals | Drift if some writers skip the update; periodic reconciliation |
| Extended reference | Copy a few stable fields from the referenced document | Avoid `$lookup` on hot reads | Stale copies when the source changes; update asynchronously |
| Schema versioning | `schemaVersion` field and readers that handle both shapes | Lazy migrations | Remove old-shape support after backfill completes |
| Outlier | Flag documents that exceed the normal array size and overflow to a side collection | Rare huge parents (celebrity followers) | Code paths must handle the flag |

Time series collections (native since 5.0) store measurements in internal buckets automatically; prefer them over hand-made buckets for metric-style data when their query and update restrictions are acceptable for the version in use.

## 2. Index design

### ESR worked example
Query: `find({ tenantId: T, status: "open", dueAt: { $lt: now } }).sort({ priority: -1 })`.
- Equality: `tenantId`, `status` (any order among themselves).
- Sort: `priority`.
- Range: `dueAt`.
- Index: `{ tenantId: 1, status: 1, priority: -1, dueAt: 1 }`. The index returns documents in `priority` order, so no blocking sort; `dueAt` is filtered within the index bounds.
- Alternative `{ tenantId: 1, status: 1, dueAt: 1, priority: -1 }` scans fewer keys when `dueAt < now` is very selective but forces an in-memory sort. Measure both with `explain` and pick by `totalKeysExamined` and latency for realistic parameters.

Sort direction: for a single-field sort direction does not matter; for multi-field sorts the index directions must match the sort or its exact inverse (`{a: 1, b: -1}` supports `sort({a: 1, b: -1})` and `sort({a: -1, b: 1})`, not `sort({a: 1, b: 1})`).

### Multikey rules
- Any indexed field that holds an array makes the index multikey; one key per element.
- A compound multikey index allows at most one array-valued field per document; inserting a document with arrays in two indexed fields fails.
- Range predicates on array fields may not be able to combine bounds; use `$elemMatch` when all conditions must apply to the same element.
- Multikey indexes cannot cover queries on the array field and are not usable as shard keys.

### Partial, sparse and unique
```javascript
// unique email only among active accounts
db.users.createIndex(
  { email: 1 },
  { unique: true, partialFilterExpression: { status: "active" } }
);
// query must include the filter predicate (or a subset of it) to use the index
db.users.find({ email: "a@example.com", status: "active" });
```
Prefer partial over sparse: it is more expressive and clearly documents intent.

### TTL
```javascript
db.sessions.createIndex({ expiresAt: 1 }, { expireAfterSeconds: 0 });   // expire at the stored time
db.events.createIndex({ createdAt: 1 }, { expireAfterSeconds: 60 * 60 * 24 * 30 });
db.runCommand({ collMod: "events", index: { keyPattern: { createdAt: 1 }, expireAfterSeconds: 60 * 60 * 24 * 14 } });
```
The TTL thread deletes in the background; deletions are not instantaneous and add write and replication load. Documents whose field is missing or not a date never expire. Watch `metrics.ttl.deletedDocuments`, `metrics.ttl.passes` and `metrics.ttl.subPasses`. For large one-off purges prefer dropping a collection per period or batched deletes off-peak.

### Wildcard
```javascript
db.products.createIndex(
  { "attributes.$**": 1 }
);
```
Useful for user-defined attribute keys; each wildcard index entry covers one field path, so it does not replace a compound index for multi-field predicates on known fields. Scope with `wildcardProjection` when indexing `$**` at the root.

### Covered queries
A query is covered when the filter and projection use only indexed fields and exclude `_id` (unless indexed): the plan shows `IXSCAN` with no `FETCH`, and `totalDocsExamined` is 0. Covering does not work through multikey array fields.

### Index lifecycle
- Index builds on populated collections take an exclusive lock only at the start and end; the build itself runs concurrently but consumes I/O and cache. Large builds on replica sets are replicated; for very large collections consider rolling builds member by member.
- `hideIndex` makes the planner ignore an index while still maintaining it; observe for a full business cycle, then drop, or `unhideIndex` instantly if latency regresses.
- Remove prefix duplicates: `{a: 1}` is redundant when `{a: 1, b: 1}` exists, unless it is much smaller and hot enough to matter.

## 3. Reading explain output

```javascript
db.orders.find({ customerId: 42, status: "open" }).sort({ createdAt: -1 }).limit(20)
  .explain("executionStats");
```
Checklist for the output:
| Field | Healthy | Problem signal |
|---|---|---|
| `winningPlan.stage` tree | `LIMIT` -> `FETCH` -> `IXSCAN` | `COLLSCAN`; `SORT` above `IXSCAN` |
| `executionStats.totalKeysExamined / nReturned` | Close to 1 | Tens or hundreds: index prefix matches but later predicates filter in the index or after fetch |
| `totalDocsExamined / nReturned` | Close to 1 (0 if covered) | High: filter applied after fetching documents |
| `executionTimeMillis` | Within budget | Dominated by one stage; inspect per-stage `executionTimeMillisEstimate` |
| `rejectedPlans` | Few | Many competing indexes; plan instability risk |
| `indexBounds` | Tight bounds on equality fields | `[MinKey, MaxKey]` on a field you filter on |

Use `explain("allPlansExecution")` to see how candidate plans performed during the trial. Use `hint()` only to test alternatives; avoid hard-coded hints in application code unless the plan is proven unstable and the hint is reviewed with each index change.

Plan cache inspection and reset:
```javascript
db.orders.aggregate([{ $planCacheStats: {} }]);
db.orders.getPlanCache().clear();          // after changing indexes, to force re-planning
```

### Worked diagnosis
Symptom: `find({ customerId: 42, status: "open" }).sort({ createdAt: -1 }).limit(20)` takes 800 ms.
1. `explain` shows `IXSCAN { customerId: 1 }` -> `FETCH` with filter `status: "open"` -> `SORT` with `totalKeysExamined: 48,000`, `totalDocsExamined: 48,000`, `nReturned: 20`.
2. Diagnosis: the customer has 48,000 orders; status is filtered after fetch and the sort is in memory.
3. Fix: `createIndex({ customerId: 1, status: 1, createdAt: -1 })`.
4. Verify: new plan `LIMIT` -> `FETCH` -> `IXSCAN` with `totalKeysExamined: 20`, `totalDocsExamined: 20`, no `SORT`; then hide `{ customerId: 1 }` if no other query needs it.

## 4. Aggregation pipeline performance
- Place `$match` first and, where possible, `$sort` immediately after it, so both can use an index; the optimiser moves some stages automatically, but write pipelines in the intended order.
- `$sort` followed by `$limit` uses a top-k sort that keeps only k documents in memory.
- Project early to drop large fields before `$group`, `$lookup` or `$unwind`.
- `$lookup`: ensure the foreign field is indexed; with sub-pipelines keep the inner `$match` selective; repeated `$lookup` on hot paths suggests an extended reference or embedding instead.
- `$unwind` multiplies documents; filter before it and use `preserveNullAndEmptyArrays` only when needed.
- `$group` on high-cardinality keys holds every group in memory; above 100 MB a stage spills only when disk use is allowed (`allowDiskUseByDefault` from 6.0, or `allowDiskUse: true`); spills are slow, so prefer pre-aggregation (computed pattern) or `$merge` into a summary collection on a schedule.
- On sharded clusters, stages after the first non-shardable stage run on one shard or `mongos`; check `explain` for `splitPipeline` and `mergerPart`.
- `$facet` runs sub-pipelines on the same input and cannot use indexes inside facets; avoid it on large inputs.

## 5. Schema validation and document migrations

### Validation levels and actions
| Option | Values | Notes |
|---|---|---|
| `validationLevel` | `strict` (default), `moderate`, `constraint` (new in 9.0) | `moderate` skips validation for updates to already-invalid documents; `constraint` guarantees every document satisfies the rules and cannot be set while invalid documents exist |
| `validationAction` | `error` (default), `warn`, `errorAndLog` (new in 8.1) | `warn` logs and allows; `errorAndLog` rejects and logs, and blocks downgrade until removed |

Find existing violations before tightening:
```javascript
const v = db.getCollectionInfos({ name: "orders" })[0].options.validator;
db.orders.find({ $nor: [v] }).limit(10);
db.orders.countDocuments({ $nor: [v] });
```

### Lazy and batched migrations
1. Deploy readers that understand old and new shapes (`schemaVersion` 1 and 2).
2. Deploy writers that write the new shape.
3. Backfill in batches by `_id` range, throttled and watching replication lag:
```javascript
let last = MinKey;
while (true) {
  const batch = db.orders.find({ _id: { $gt: last }, schemaVersion: { $ne: 2 } })
    .sort({ _id: 1 }).limit(1000).project({ _id: 1 }).toArray();
  if (batch.length === 0) break;
  const ids = batch.map(d => d._id);
  db.orders.updateMany(
    { _id: { $in: ids }, schemaVersion: { $ne: 2 } },
    [ { $set: { "shipping.country": { $ifNull: ["$country", "unknown"] }, schemaVersion: 2 } },
      { $unset: "country" } ],
    { writeConcern: { w: "majority" } }
  );
  last = ids[ids.length - 1];
  sleep(100);                      // throttle; adjust from observed lag
}
```
4. Tighten the validator to require the new shape; remove old-shape code paths.
5. Keep the migration idempotent (the `$ne: 2` guard) so it can be restarted.
