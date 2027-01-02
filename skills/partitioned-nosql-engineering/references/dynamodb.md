# Amazon DynamoDB

Freshness: verify against the Amazon DynamoDB Developer Guide and the Service Quotas console for the account and region; last reviewed 2026-12. Quotas marked adjustable can be raised through Service Quotas. Figures below are defaults at review time.

## 1. Limits that shape designs
| Limit | Value | Design consequence |
|---|---|---|
| Item size | 400 KB including attribute names | Store large blobs in S3 with a pointer; keep attribute names short on hot tables |
| Query/Scan page | 1 MB of data per call before filters | Paginate with `LastEvaluatedKey`; filters do not reduce consumed capacity |
| Per-partition throughput | 3,000 RCU and 1,000 WCU per partition | One partition key value cannot exceed this regardless of table capacity |
| Table throughput default | 40,000 RCU and 40,000 WCU per table (adjustable) | Request increases ahead of launches |
| LSIs per table | 5 (not adjustable), only at table creation | Decide LSIs up front |
| GSIs per table | 20 (adjustable) | Prefer overloaded GSIs in single-table designs |
| Projected non-key attributes | 100 across all indexes with `INCLUDE` | Project only what queries need |
| Item collection with an LSI | 10 GB per partition key value | Tables with LSIs need bounded item collections |
| Transactions | Up to 100 actions, 4 MB per request | Split large business operations or use sagas |
| Stream readers | Up to 2 simultaneous readers per shard (1 recommended with global tables) | Fan out through Lambda, Kinesis Data Streams or EventBridge Pipes for many consumers |
| Provisioned decreases | 4 at any time, then 1 per hour after, up to 27 per day | Auto scaling cannot drop capacity quickly after peaks |

Capacity unit sizes: one RCU is one strongly consistent read per second of up to 4 KB, or two eventually consistent reads. One WCU is one write per second of up to 1 KB. Transactional reads and writes cost twice the standard units.

## 2. Keys and partitions
- Choose a partition key with high cardinality and even request distribution: user id, order id, device id. Avoid date, status or tenant-only keys for high-rate tables.
- Use the sort key for hierarchies and ranges: `PK = CUSTOMER#123`, `SK = ORDER#2026-12-01#9876` supports "orders for a customer in a date range".
- **Single-table design** stores several entity types under shared keys to fetch related items in one `Query`. It suits stable, known access patterns. It makes ad hoc analytics, per-entity backup or capacity settings, and onboarding harder. Export to S3 for analytics.
- **Burst capacity** keeps up to 300 seconds of unused throughput for short spikes. **Adaptive capacity** shifts throughput to hot partitions and can isolate frequently accessed items onto their own partitions. It does not split an item collection when the table has an LSI, and it cannot exceed the per-partition limits for a single key.
- Write sharding for a hot key: `PK = LEADERBOARD#2026-12-27#<0..9>`, written randomly or by hash and read with 10 parallel queries. Calculate the shard count from peak rate divided by 1,000 WCU with headroom.

## 3. Consistency, conditions and transactions
- Reads are eventually consistent by default. `ConsistentRead=true` gives strongly consistent reads on tables and LSIs, at twice the cost of eventually consistent reads. GSIs and streams support only eventual consistency.
- Single-item operations are atomic. A `ConditionExpression` (for example `attribute_not_exists(PK)` for create-if-absent, or `version = :v`) makes the write conditional. A failure raises `ConditionalCheckFailedException` and, with `ReturnValuesOnConditionCheckFailure`, can return the current item without a second read.
- `TransactWriteItems`: up to 100 actions (Put, Update, Delete, ConditionCheck) on distinct items in the same account and region. All succeed or none do. No two actions may target the same item.
  - `ClientRequestToken` makes the call idempotent for 10 minutes. Reusing the token with different parameters returns `IdempotentParameterMismatch`.
  - Conflicts with concurrent operations cancel the transaction with `TransactionCanceledException`. Inspect `CancellationReasons` per action and retry with backoff.
  - Changes reach GSIs, streams and backups after the commit, not atomically with it. A reader of a GSI can see part of a transaction.
  - Transactions cannot target indexes directly.
- Isolation: transactional operations are serializable with respect to other transactional and single-item operations. Plain reads of multiple items (`BatchGetItem`, `Query`, `Scan`) are read-committed and can observe a partially applied transaction across items. Use `TransactGetItems` for a consistent multi-item snapshot.

## 4. Secondary indexes
| | GSI | LSI |
|---|---|---|
| Key | Any partition and sort key | Same partition key, different sort key |
| When | Created any time | Only at table creation |
| Consistency | Eventually consistent only | Strong or eventual |
| Capacity | Own throughput (provisioned) or on-demand | Shares the base table's |
| Size impact | None on base table item collections | 10 GB per partition key value including index items |

- An under-provisioned GSI throttles writes to the base table. Size GSI write capacity for every base write that changes projected or key attributes.
- Sparse indexes include only items carrying the index key attribute, which makes them cheap filtered views.
- Adding a GSI to a large table backfills it in the background. Monitor `OnlineIndexPercentageProgress` and keep base writes within capacity during the build.

## 5. TTL
- The TTL attribute must be a Number holding a Unix epoch time in seconds. Items whose TTL is in the past are deleted by a background process, typically within a few days, not at the exact time.
- Expired but not yet deleted items still appear in reads. Filter on the TTL attribute when exactness matters.
- TTL deletes consume no write capacity on the table. They appear in DynamoDB Streams as service deletions (`userIdentity` principal `dynamodb.amazonaws.com`), so consumers can tell them apart from user deletes. In global tables, replicated TTL deletes consume replicated write units in other replicas.
- TTL does not replace erasure obligations with deadlines. Delete explicitly when a deadline applies.

## 6. Capacity modes
| Mode | Fit | Notes |
|---|---|---|
| On-demand | New tables, spiky or unpredictable traffic, many idle tables | Pay per request; per-partition limits still apply. An optional maximum throughput setting caps cost and protects downstream systems |
| Provisioned with auto scaling | Steady, forecastable load with high utilisation | Cheaper at sustained use; auto scaling reacts in minutes, so pre-scale for known spikes and respect decrease limits |
| Warm throughput | Known launches or migrations | Pre-warm a table or index to a stated read and write level before the event |
| Table class | Standard or Standard-Infrequent Access | Standard-IA lowers storage cost and raises request cost; for storage-dominated tables |

## 7. Streams and CDC
- DynamoDB Streams keep records for 24 hours. Each modification appears exactly once in the stream, and records for a given item are in modification order. Ordering across items is not guaranteed.
- Choose `StreamViewType` (`KEYS_ONLY`, `NEW_IMAGE`, `OLD_IMAGE`, `NEW_AND_OLD_IMAGES`) to fit consumers. Old images are needed for audit and some sync patterns.
- Lambda event source mappings retry failed batches. Configure partial batch responses, bisect on error, maximum retry attempts and an on-failure destination, and make handlers idempotent: a record can be processed more than once even though it appears once.
- Kinesis Data Streams for DynamoDB is an alternative with longer retention and more consumers. It has a different ordering and duplicate profile, so check its documentation.

## 8. Backup, PITR and restore
- PITR has a recovery period configurable from 1 to 35 days (`RecoveryPeriodInDays`) at the same price regardless of period. The latest restorable time is typically about five minutes before now.
- Every restore (PITR or on-demand backup) creates a new table. Re-create auto scaling policies, IAM policies, alarms, stream settings, TTL and tags that are not restored, then switch the application by configuration.
- On-demand backups and AWS Backup copies provide longer retention and cross-account or cross-region copies.
- Enable deletion protection on production tables. Restrict `dynamodb:DeleteTable` and `RestoreTableFromBackup` to a break-glass role.
- Rehearse: restore to a timestamp, validate row counts and checksums against a sample, and measure total time including re-configuration.

## 9. Global tables
- Version 2019.11.21 is current. Use it rather than the legacy 2017 version.
- **MREC** (multi-Region eventual consistency, the default): every replica accepts writes, replication is asynchronous, and concurrent writes to the same item resolve by last writer wins. Writes can be lost on conflict, and a region outage can lose recently replicated writes.
- **MRSC** (multi-Region strong consistency): exactly three regions (three replicas, or two replicas plus a witness). Strongly consistent reads return the latest write from any replica, with RPO 0.
  - Writes are slower, and concurrent conflicting writes fail with `ReplicatedWriteConflictException`.
  - MRSC does not support TTL, LSIs or transactions. GSI reads remain eventually consistent.
  - An existing single-Region table, empty or holding data, can be converted to MRSC with `UpdateTable` (`MultiRegionConsistency=STRONG`). An MREC global table cannot be converted to MRSC, or back, directly.
- Avoid MREC conflicts by giving each item a home region for writes, or by using attributes that merge safely (separate per-region counters summed on read).
- The service level agreement for global tables is higher than for single-region tables (99.999% at review time). Verify the current SLA wording before quoting it.

## 10. Migration and backfill
1. Model the target access patterns and keys first. Do not lift a relational schema table-for-table.
2. Choose the load path: import from S3 into a new table for an initial bulk load, or parallel writers with `BatchWriteItem` and exponential backoff on `UnprocessedItems`.
3. Pre-warm or raise capacity for the load. Watch per-partition throttling caused by sorted input; shuffle input order so writes spread across partitions.
4. For a live system, capture changes from the source during the backfill (CDC), apply them idempotently with conditional writes on a version or timestamp, and compare samples before switching reads.
5. To backfill a new attribute in place, run a parallel `Scan` with `TotalSegments` and checkpoint each segment. Use `UpdateItem` with a condition so concurrent application writes are not overwritten, and rate-limit below spare capacity.
6. Keep the old path available until reconciliation passes and the rollback window ends.

## 11. Diagnostics
| Symptom | Check |
|---|---|
| Throttling | CloudWatch `ThrottledRequests`, `ReadThrottleEvents`, `WriteThrottleEvents` per table and per GSI; throttling exception reason fields; consumed vs provisioned capacity |
| Hot keys | CloudWatch Contributor Insights for DynamoDB (most accessed and most throttled keys) |
| Latency | `SuccessfulRequestLatency` per operation; client-side retries and connection reuse; DAX only for eventually consistent, read-heavy paths |
| Transaction failures | `TransactionConflict` metric; `CancellationReasons` per action |
| Stream lag | Lambda `IteratorAge`; failed batch destinations |
| Global table lag | `ReplicationLatency` per replica region |
