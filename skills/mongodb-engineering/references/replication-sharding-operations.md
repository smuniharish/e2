# Replication, Sharding and Operations in MongoDB

Freshness: verify against the MongoDB manual and release notes for your server version and FCV; last reviewed 2026-12 against the 9.0 documentation. Version notes are given inline.

## 1. Replica sets in practice

### Topology
- Use three or more data-bearing voting members in separate failure domains. A primary-secondary-arbiter set cannot acknowledge `w: "majority"` writes when one data-bearing member is down while the arbiter still counts towards the voting majority; prefer replacing arbiters with data-bearing members.
- At most seven voting members; additional members are non-voting.

### Elections and rollback
- Failover is detected within `electionTimeoutMillis` (default 10 seconds); drivers retry retryable writes and reads once after a primary change.
- Writes acknowledged with `w: 1` that had not replicated to a majority are rolled back when the old primary rejoins; rolled-back documents are written to rollback files for manual review.
- Rehearse: under synthetic write load run `rs.stepDown(60)`, measure client error rate and time to recover, and confirm that every acknowledged majority write is present afterwards.

Health checks:
```javascript
rs.status().members.map(m => ({ name: m.name, state: m.stateStr, health: m.health,
                                optimeDate: m.optimeDate, lastHeartbeatMessage: m.lastHeartbeatMessage }));
rs.printReplicationInfo();             // oplog size and time window
rs.printSecondaryReplicationInfo();    // lag per secondary
```
Resize the oplog online with `db.adminCommand({ replSetResizeOplog: 1, size: <MB> })` on each member, or set `minRetentionHours` so the window survives write bursts.

### Read and write concern combinations
| Goal | Write concern | Read concern | Read preference |
|---|---|---|---|
| Durable writes, read latest committed | `majority` | `majority` | `primary` |
| Read-your-writes on secondaries | `majority` | `majority` in a causally consistent session | `secondaryPreferred` |
| Fast analytics tolerating staleness | n/a | `local` | `secondary` with tags, `maxStalenessSeconds` |
| Linearizable compare-and-set read | `majority` | `linearizable` | `primary` with `maxTimeMS` |

Check cluster-wide defaults with `db.adminCommand({ getDefaultRWConcern: 1 })` and set them with `setDefaultRWConcern`; collection-level or driver-level settings can still override them, so audit connection strings and client options.

Independent testing (for example Jepsen's MongoDB 4.2.6 analysis) found anomalies when weaker read and write concerns were combined with transactions; current versions have changed defaults and fixed bugs, but the lesson holds: test the exact concern combinations you use under failover.

## 2. Transactions
- Supported on replica sets and sharded clusters, not on standalone servers.
- Default lifetime 60 seconds (`transactionLifetimeLimitSeconds`, set on every `mongod`; restricted on Atlas). Expired transactions are aborted by a periodic cleanup.
- Lock acquisition waits 5 ms by default (`maxTransactionLockRequestTimeoutMillis`) before aborting.
- Each oplog entry for a transaction must fit the 16 MB BSON limit, but large transactions span multiple entries; very large transactions can abort with `TransactionTooLargeForCache`.
- On sharded clusters, transactions touching several shards use two-phase commit coordinated by one shard; they cannot write to shards containing an arbiter.
- Errors labelled `TransientTransactionError` mean retry the whole transaction; `UnknownTransactionCommitResult` means retry the commit. The driver `withTransaction` callback API does both; keep non-idempotent side effects outside the callback.
- Prefer single-document atomicity: `findOneAndUpdate` with a conditional filter and `$inc`, or embedding the data the invariant covers.

## 3. Sharding

### Shard key selection
Score candidate keys against the dominant workload:
| Property | Why it matters | How to check |
|---|---|---|
| Cardinality | Upper bound on how many ranges the data can split into | `db.c.aggregate([{ $group: { _id: "$key" } }, { $count: "n" }])` on a sample |
| Frequency | A hot value creates a jumbo range on one shard | Top values by count |
| Monotonicity | Increasing keys (ObjectId, timestamp) send all inserts to the last range | Inspect value generation |
| Query targeting | Queries with the key prefix go to one shard; others scatter | Fraction of top queries that include the key |

Where available, `analyzeShardKey` and `configureQueryAnalyzer` sample real queries and report cardinality, frequency, monotonicity and targeting metrics; use them on a copy or with conservative sampling rates.

Typical choices: `{ tenantId: 1, _id: 1 }` for multi-tenant data with tenant-scoped queries (watch very large tenants); `{ deviceId: "hashed" }` for even ingest when range queries on the key are not needed; compound `{ region: 1, customerId: 1 }` with zones for data residency.

### Balancing
- The balancer runs on the config server primary and moves one range per shard at a time; for a collection it starts when the data-size difference between the fullest and emptiest shards reaches three times the range size (default range size 128 MB, so about 384 MB).
- Configure per collection with `configureCollectionBalancing`; schedule a balancing window for busy periods; do not leave the balancer disabled for long.
- Observe with `sh.status()`, `sh.balancerCollectionStatus("db.coll")` and the `config.changelog` collection.
- Since 8.2, long-running secondary reads in a sharded cluster may be terminated before orphan cleanup after a migration (`terminateSecondaryReadsOnOrphanCleanup`); keep secondary reads short or account for this.

### Changing the shard key
| Option | Version | Cost | Use when |
|---|---|---|---|
| Refine (`refineCollectionShardKey`, add suffix fields) | 4.4+ | Metadata change plus index | Key has good prefix but low cardinality |
| Reshard (`reshardCollection`) | 5.0+ | Full copy: about twice (collection + indexes) storage spread across recipients, CPU under 80 percent and I/O under 50 percent recommended, about two seconds of blocked writes at commit | Key is fundamentally wrong |
| Reshard to the same key (`forceRedistribution: true`) | 8.0+ | As above | Spread data onto new shards quickly |
| `moveCollection` / `unshardCollection` | 8.0+ | Copy of one collection | Place an unsharded collection on a specific shard, or unshard |

Resharding procedure outline:
1. Confirm requirements: one resharding at a time, `writeConcernMajorityJournalDefault: true`, unique indexes compatible with the new key, storage headroom on recipients.
2. Create the supporting index for the new key if required, then run `db.adminCommand({ reshardCollection: "app.orders", key: { tenantId: 1, orderId: 1 } })`.
3. Monitor with `db.getSiblingDB("admin").aggregate([{ $currentOp: { allUsers: true, localOps: false } }, { $match: { type: "op", "originatingCommand.reshardCollection": "app.orders" } }])` and watch `remainingOperationTimeEstimatedSecs`.
4. Avoid DDL on the collection during the operation (index creation and drops, `collMod`, rename are not supported while it runs); `addShard`, `removeShard` and `dropDatabase` wait.
5. After completion rebuild any Atlas Search indexes and verify targeting with `explain`.
6. `abortReshardCollection` cancels before the commit point.

## 4. Change streams
- Available on replica sets and sharded clusters; built on the oplog, so resumability is bounded by the oplog window.
- Persist the event `_id` (resume token) after processing and restart with `resumeAfter` or `startAfter`; do not modify `_id` in the change stream pipeline.
- From 6.0, enable `changeStreamPreAndPostImages` per collection to receive document versions before and after changes; pre-images are stored and expire per cluster settings, so they add storage.
- Filter early in the change stream pipeline (`$match` on `operationType` and namespace) to reduce load.
- Delivery to consumers is at-least-once across restarts; make consumers idempotent (for example upsert keyed by document id and cluster time).

```javascript
const cs = db.orders.watch(
  [{ $match: { operationType: { $in: ["insert", "update", "replace"] } } }],
  { fullDocument: "updateLookup", resumeAfter: loadToken() }
);
for await (const ev of cs) { await handle(ev); saveToken(ev._id); }
```

## 5. Backup and point-in-time recovery
| Method | Consistency | PITR | Fits |
|---|---|---|---|
| `mongodump` / `mongorestore` | Per collection; `--oplog` adds writes during the dump (full dump of a replica set member only) | No (point of dump end) | Small deployments, logical exports, selective restore; not for collections using Queryable Encryption or CSFLE; `--oplog` not on sharded clusters |
| Filesystem or block snapshots | Consistent if journal is on the same volume, otherwise lock with `fsyncLock` | No, snapshots only | Large replica sets |
| Ops Manager / Cloud Manager continuous backup (Enterprise) | Snapshots plus oplog | Yes | Self-managed replica sets and sharded clusters |
| Atlas Cloud Backup with continuous backup | Snapshots plus oplog | Yes, within configured window | Atlas clusters |

Sharded clusters need cluster-wide consistent snapshots (stop the balancer or use tooling that coordinates shards and the config server). Every backup design needs a scheduled restore test: restore to an isolated cluster, check counts and sample checksums per collection, record duration against RTO.

## 6. Security
- Enable authorization (`security.authorization: enabled`) and use SCRAM-SHA-256 or x.509; internal member authentication with keyfiles or x.509.
- Create one user per application with a custom role scoped to the needed actions and collections; separate migration and administration users.
- `net.tls.mode: requireTLS`; bind to private addresses; restrict by network policy.
- Disable server-side JavaScript (`security.javascriptEnabled: false`) where not needed.
- Field-level protection: client-side field level encryption (deterministic or random) or Queryable Encryption, which the current documentation describes as supporting equality, range, prefix, suffix and substring queries; check the compatibility and limitations pages for your server and driver versions. Encrypted collections redact fields from some diagnostics.
- Enable auditing (Enterprise and Atlas) for privileged actions.

## 7. Diagnostics

### Slow operations
- Slow operations above `slowms` (default 100 ms) are written to the log; logging is based on working time, so lock and flow control waits do not count towards the threshold.
- Profiler: level 0 (off, default), 1 (slow operations or those matching a filter), 2 (all operations; avoid in production).
```javascript
db.setProfilingLevel(1, { slowms: 50, sampleRate: 0.2 });
db.system.profile.find({ millis: { $gt: 200 } }).sort({ ts: -1 }).limit(10)
  .project({ op: 1, ns: 1, millis: 1, planSummary: 1, keysExamined: 1, docsExamined: 1, nreturned: 1 });
```
Group by `planSummary` and query shape (`queryHash`) to rank by total time rather than single worst execution.

### Live state
```javascript
db.currentOp({ active: true, secs_running: { $gt: 5 } });     // long operations
db.killOp(opid);                                             // only with authorization
const s = db.serverStatus();
s.wiredTiger.cache["bytes currently in the cache"];
s.wiredTiger.cache["tracked dirty bytes in the cache"];
s.opcounters; s.connections; s.metrics.ttl;
```

### Symptom table
| Symptom | Likely cause | Check |
|---|---|---|
| Latency rises with flat QPS | Working set no longer fits cache | Cache used and dirty ratios, disk read rate |
| Writes stall periodically | Checkpoints or eviction pressure | Dirty bytes, disk throughput |
| Lag on one secondary | Slower disk or long-running reads on it | `rs.printSecondaryReplicationInfo()`, host metrics |
| CPU high on `mongos` | Scatter-gather queries or large merges | Profiler on shards, `explain` shard count |
