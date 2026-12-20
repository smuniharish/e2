# Windowing, Watermarks and State

Freshness: Flink SQL syntax below matches the current Flink 2.x documentation; check operator names and configuration keys against the current documentation of your stream processor; last reviewed 2026-12.

## 1. Time semantics in practice
| Timestamp | Source | Use |
|---|---|---|
| Event time | Producer sets when the fact occurred (device clock, transaction commit time) | Business aggregations, windows, joins |
| Ingestion time | Broker append time | Fallback when producer clocks are untrusted; still deterministic on replay |
| Processing time | Processor wall clock | Operational metrics, timeouts; not reproducible on replay |

Clock hygiene:
- Producers should emit UTC timestamps with explicit precision; validate against a plausible range (reject events from far in the future, which would advance watermarks and make everything else late).
- Mobile and IoT producers buffer offline for hours or days; measure their lateness distribution separately and consider a separate pipeline or long allowed lateness for them.

## 2. Watermark strategies
- **Bounded out-of-orderness**: watermark = max event time seen minus bound B. Choose B from measured lateness (for example p99.9). Simple and common.
- **Per-partition watermarks**: the operator's watermark is the minimum across input partitions; one slow or empty partition holds everything back. Configure idleness so an inactive partition is excluded after a timeout.
- **Punctuated/heuristic**: sources that know completeness (end-of-file markers, CDC transaction boundaries) can emit precise watermarks.

Measuring lateness: record `processing_time - event_time` and `watermark - event_time` at ingestion; publish percentiles; review after producer changes.

## 3. Windows and triggers
| Window | Definition | State cost | Example |
|---|---|---|---|
| Tumbling(size) | Fixed, non-overlapping | One aggregate per key per window | Per-minute API calls per customer for billing |
| Sliding/Hopping(size, slide) | Fixed size, start every slide | size/slide aggregates per event | 1-hour error rate updated every 5 minutes (12 windows per event) |
| Session(gap) | Extends while events arrive within gap per key; merges | One growing window per active key | Web sessions with 30-minute inactivity gap |
| Cumulative | Expanding window within a period | One per key per step | Today's running revenue emitted every minute |

Triggers:
- **On watermark**: emit once when the watermark passes the window end; lowest revision count.
- **Early firings**: periodic speculative results before completion (dashboards).
- **Late firings**: updates for events within allowed lateness.

Downstream must know whether it receives append-only final values or upserts/retractions. If the sink is append-only (for example files without merge), emit only after watermark plus allowed lateness, and route later events to a correction path.

Session window example (Flink SQL window table-valued function; current releases support it in streaming mode only, not batch):
```sql
SELECT window_start, window_end, user_id, COUNT(*) AS events
FROM TABLE(SESSION(TABLE clicks PARTITION BY user_id, DESCRIPTOR(event_time), INTERVAL '30' MINUTES))
GROUP BY window_start, window_end, user_id;
```

Hopping window example:
```sql
SELECT window_start, window_end, service, AVG(latency_ms) AS avg_latency
FROM TABLE(HOP(TABLE requests, DESCRIPTOR(event_time), INTERVAL '5' MINUTES, INTERVAL '1' HOUR))
GROUP BY window_start, window_end, service;
```
(`HOP` takes the slide before the size.)

## 4. Late data policy template
| Lateness after window end | Action |
|---|---|
| Within watermark bound | Included normally |
| Within allowed lateness | Window result updated; downstream receives an upsert |
| Beyond allowed lateness | Written to `late_events` side output with reason; nightly batch correction job reconciles affected windows |

State that policy in the dataset contract so consumers know results can change and for how long.

## 5. Deduplication
Producers retry, brokers redeliver, and CDC connectors may re-emit after restarts. Deduplicate on a stable event id within a bounded horizon:
- Keyed state: key by event id, keep a marker with TTL equal to the maximum redelivery horizon (for example 24 hours); drop events whose marker exists.
- Sink-side: unique constraint on event id, or upsert by entity key with a version or sequence number so older versions never overwrite newer ones:
```sql
INSERT INTO account_balance (account_id, balance, source_seq)
VALUES ($1, $2, $3)
ON CONFLICT (account_id) DO UPDATE
SET balance = EXCLUDED.balance, source_seq = EXCLUDED.source_seq
WHERE account_balance.source_seq < EXCLUDED.source_seq;
```

## 6. Stream joins
| Join | Mechanism | State |
|---|---|---|
| Stream to table (enrichment) | Lookup against a changelog-backed table or external store | Table size; external lookups add latency and failure modes; cache with TTL |
| Interval join (orders with payments within 1 hour) | Buffer both sides within time bounds | Proportional to rate times interval |
| Temporal join (price as of event time) | Versioned table keyed by validity | Versions retained for lateness horizon |
| Unbounded regular join | Keeps all rows of both sides | Grows forever unless TTL set; avoid for high-volume streams |

## 7. State sizing and management
Estimate: active keys x bytes per key x (windows retained per key). Example: 5 million active users x 200 bytes x 3 open windows is roughly 3 GB before backend overhead and replication; plan for growth and checkpoint transfer time.

Controls:
- State TTL aligned with business semantics (session gap plus allowed lateness; dedup horizon).
- Incremental checkpoints for large state where supported.
- Compact representations (approximate distinct counts with HyperLogLog-style sketches when exactness is not required, stated explicitly).
- State schema evolution: use serializers that support evolution; take a savepoint before upgrading operators; keep operator ids stable so state maps to the new job graph.

## 8. Checkpoint configuration guidance
| Parameter (conceptual) | Guidance |
|---|---|
| Interval | Short enough that replay after failure fits the recovery-time target; long enough that checkpoint overhead stays a small fraction of processing |
| Timeout | Larger than worst-case checkpoint duration at peak; alert on failures |
| Minimum pause between checkpoints | Prevents back-to-back checkpoints starving processing |
| Retained checkpoints / savepoints | Keep at least one externalized checkpoint for restart after job cancellation |
| Alignment | Unaligned checkpoints reduce latency under backpressure at the cost of larger snapshots |

Recovery time is roughly: detection time + restart/scheduling time + state restore time + replay of events since the last checkpoint. Measure each term in a drill.
