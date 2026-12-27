# MongoDB Engineering: key concepts, implementation patterns, troubleshooting

Detail moved out of [SKILL.md](../SKILL.md) so the skill stays small enough to load in full. Read it when the task needs it.

## Key concepts

- **Document and BSON limits**: a document may be at most 16 mebibytes; larger binary payloads belong in GridFS or object storage. Deep nesting and unbounded arrays degrade performance long before the hard limit.
- **WiredTiger**: the storage engine; document-level concurrency control, compression and an internal cache. The working set (hot documents plus hot index pages) should fit in the cache.
- **Query planner and plan cache**: for a query shape with several candidate indexes the planner races plans in a trial period, caches the winner and re-plans when the cached plan underperforms. `explain()` exposes `winningPlan`, `rejectedPlans` and execution statistics.
- **Indexes**: B-tree indexes with these variants: compound (field order matters), multikey (any indexed array field; a compound index may contain at most one array field per document), partial (`partialFilterExpression`), sparse, TTL (single date field, removed by a background thread), unique, hashed (for hashed sharding), wildcard (`$**`) and text or geospatial. A collection has at most 64 indexes and a compound index at most 32 fields.
- **Replica set**: one primary plus secondaries replicating the oplog; elections use a Raft-inspired protocol; `electionTimeoutMillis` defaults to 10 seconds. Writes not replicated to a majority can be rolled back after failover.
- **Write concern**: the implicit default is `w: "majority"` (with arbiter edge cases); `j: true` waits for the journal. **Read concern**: `local`, `available`, `majority`, `linearizable`, `snapshot`. **Read preference**: which member serves the read; secondaries can be stale.
- **Causal consistency**: client sessions with causal consistency plus majority read and write concerns provide read-your-writes and monotonic reads across members.
- **Transactions**: multi-document ACID transactions on replica sets and sharded clusters (not standalone servers); default lifetime limit 60 seconds (`transactionLifetimeLimitSeconds`) and a default 5 ms lock acquisition wait; they consume cache and coordination.
- **Sharding**: `mongos` routes by shard key ranges (or hashed values); the balancer moves ranges when the data-size difference for a collection reaches three times the range size (default range size 128 MB). Queries without the shard key prefix scatter to all shards.
- **Oplog window**: the time span the oplog covers; it bounds how long a secondary can be offline, how far back change streams can resume and the recovery granularity of oplog-based backups.

## Implementation patterns

Index following Equality, Sort, Range, then verify use:
```javascript
db.orders.createIndex(
  { customerId: 1, status: 1, createdAt: -1 },
  { name: "cust_status_created" }
);
db.orders.aggregate([{ $indexStats: {} }, { $project: { name: 1, "accesses.ops": 1 } }]);
db.orders.hideIndex("customerId_1");      // hide a redundant prefix before dropping it
```

Bounded array with an atomic update (no transaction needed):
```javascript
db.products.updateOne(
  { _id: productId },
  {
    $push: { recentReviews: { $each: [review], $sort: { at: -1 }, $slice: 10 } },
    $inc: { reviewCount: 1 }
  }
);
```

Transaction with retries handled by the driver callback API (Node.js):
```javascript
const session = client.startSession();
try {
  await session.withTransaction(async () => {
    const debit = await accounts.updateOne(
      { _id: from, balance: { $gte: amt } }, { $inc: { balance: -amt } }, { session });
    if (debit.modifiedCount !== 1) throw new Error("insufficient funds");   // aborts the transaction
    await accounts.updateOne({ _id: to }, { $inc: { balance: amt } }, { session });
    await ledger.insertOne({ from, to, amt, at: new Date() }, { session });
  }, { readConcern: { level: "snapshot" }, writeConcern: { w: "majority" } });
} finally {
  await session.endSession();
}
```
Detailed procedures are in the reference files.

## Troubleshooting

- `totalDocsExamined` far above `nReturned`: the index does not cover the filter; add the filtered field in ESR order or use a partial index.
- `SORT` stage spilling to disk or memory errors: the index does not provide the sort order; reorder keys, and use `allowDiskUse` only as a stop-gap.
- Many rejected plans and plan flips: several indexes compete; drop redundant ones or create a targeted index; `planCacheClear` after changes.
- High WiredTiger cache dirty ratio and application stalls: write bursts or large transactions exceed eviction capacity; reduce batch sizes, check disk throughput.
- `currentOp` shows many long operations: identify with `db.currentOp({ active: true, secs_running: { $gt: 5 } })` and check for index builds or collection scans.
- Election storms: network partitions, overloaded primary or misconfigured priorities; check `rs.status()` and logs for heartbeat failures.
