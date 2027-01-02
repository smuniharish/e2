# Message Brokers and Queues

Freshness: RabbitMQ facts follow the RabbitMQ 4.4 documentation (4.4.2 released 2026-12-07; 4.3.x community support ends 2027-01-31); Kafka contrast points follow the Apache Kafka 4.4 design documentation; Amazon SQS, Google Cloud Pub/Sub and Azure Service Bus facts follow the providers' documentation as fetched in 2026-12. Managed-service quotas change without a version number, so re-check the linked quota pages before sizing; last reviewed 2026-12.

Contents: 1. Selection decision table - 2. Delivery contract per broker - 3. Idempotent consumer - 4. Poison messages and dead-lettering - 5. Ordering - 6. Backpressure and flow control - 7. Failure modes and recovery - 8. Testing and verification - 9. Version notes and sources - 10. Limitations

This reference covers queue-style brokers and contrasts them with Kafka. For log-based streaming, partitions, consumer groups and Kafka transactions use the [Kafka engineering skill](../../kafka-engineering/SKILL.md) and its [producers, consumers and delivery reference](../../kafka-engineering/references/producers-consumers-delivery.md). Outbox/inbox, sagas and consistency models are in [Consistency and delivery](consistency-and-delivery.md); retries, deadlines and circuit breakers are in [Coordination and failure handling](coordination-and-failure.md).

## 1. Selection decision table

Start from the consumption model, not the product.

| Need | Best fit | Why | Watch out for |
|---|---|---|---|
| Work queue: each message handled once by one of N competing workers, deleted after success | RabbitMQ quorum queue, SQS standard, Service Bus queue | Per-message ack/lock, broker-side redelivery and DLQ | All are at-least-once; handlers must be idempotent |
| Per-entity ordering with parallelism across entities | SQS FIFO (`MessageGroupId`), Service Bus sessions, Pub/Sub ordering keys, RabbitMQ single active consumer or super streams | Order is held per group/session/key while other keys proceed | A slow or poisoned key blocks only its own group, but it does block it |
| Fan-out of one event to many independent subscribers | Pub/Sub topic plus subscriptions, Service Bus topic plus subscriptions, RabbitMQ exchanges or streams, SNS to SQS | Each subscriber has its own cursor/queue and DLQ | Each subscription is billed and monitored separately; filter changes may need a new subscription (Pub/Sub filters cannot be edited) |
| Replay history, many readers at different positions, large retained backlog | Kafka, RabbitMQ streams | Non-destructive log with offsets | Queue brokers delete on ack; replay needs a separate archive |
| Very high sustained throughput with partitioned ordering and stream processing | Kafka (see the Kafka skill) | Partitioned log, consumer groups, transactions | Partition count bounds parallelism; operating cost |
| Request/reply or long-running workflow state per conversation | Service Bus sessions (session state), RabbitMQ reply-to/direct reply-to | Broker keeps per-session lock and optional state | Session locks are exclusive; idle sessions hold capacity |
| Serverless, zero-operations queue on AWS | SQS | No brokers to run, elastic | 1 MiB message limit, 12 h visibility ceiling, no replay |
| Cross-region global topic on Google Cloud | Pub/Sub | Global topics, regional storage controls | Exactly-once is single-region and pull-only |

Rules of thumb:
- Choose a queue when the unit of work is "do this once"; choose a log (Kafka or RabbitMQ streams) when the unit is "this happened" and more than one reader or replay matters.
- Do not pick a broker for "exactly-once". Every option here is at-least-once at the application boundary; the feature names below narrow duplicate windows but do not remove the need for an idempotent consumer.
- Managed (SQS, Pub/Sub, Service Bus) trades configurability for no broker operations; self-managed RabbitMQ gives protocol flexibility (AMQP 0-9-1, AMQP 1.0, MQTT, STOMP, stream protocol) at the cost of running a cluster.

## 2. Delivery contract per broker

### RabbitMQ (4.4)
- Queue types: quorum queues (Raft-replicated, durable only, the default choice for replicated data; classic queue mirroring was removed in 4.0), classic queues (single node, non-replicated, suitable for temporary and exclusive queues) and streams (append-only replicated log, declared with `x-queue-type=stream`, which cannot be set by policy).
- Quorum queues are not the right tool for temporary queues, lowest possible latency, very long backlogs (the docs point backlogs in the millions of messages to streams) or very large fan-outs. Review topology when a cluster approaches thousands of quorum queues.
- Consumer acknowledgements: automatic ack is "fire and forget" and unsafe for work queues. Use manual acks on the same channel that received the delivery (acking on another channel raises "unknown delivery tag"). Unacked deliveries are requeued with `redelivered=true` when the channel or connection closes.
- Prefetch (`basic.qos`) bounds unacked deliveries per consumer; 0 means unlimited. Quorum queues cap prefetch at 2,000. The docs suggest values in the 100-300 range as a starting point. Prefetch does not apply to `basic.get` polling.
- Publisher confirms (`confirm.select`): a confirm for a persistent message to a durable queue arrives after it is persisted (fsync is batched, so confirms arrive in bursts); for quorum queues after a quorum of replicas accepted it. Confirms can arrive out of order across queues; handle them asynchronously with a map of outstanding sequence numbers. Transactions (`tx.select`) are far slower and rarely justified.
- Consumer timeout: default 30 minutes (`consumer_timeout = 1800000` ms). From 4.3 it is enforced only for quorum queues and can be set per queue (`x-consumer-timeout` argument or `consumer-timeout` policy key) or per consumer. On expiry an AMQP 0-9-1 channel is closed with `PRECONDITION_FAILED` or the consumer is cancelled, and the deliveries return to the queue.
- Streams: retention by `x-max-length-bytes` and `x-max-age`; consumers choose a start with `x-stream-offset` (`first`, `last`, `next`, a numeric offset, a timestamp or an interval) and must set QoS. Single active consumer and super streams (partitioned streams) need the native stream protocol client.

### Apache Kafka (4.4) - contrast only
Kafka depth (producer idempotence settings, transactions, rebalancing) lives in the Kafka skill; these points exist so the selection above compares like with like.
- A record is committed once every in-sync replica has it, and consumers only ever see committed records. Durability therefore depends on replication settings, not on an ack per consumer.
- Consumer groups deliver at-least-once by default: the consumer owns its offset, so committing after processing gives at-least-once and committing before gives at-most-once. There is no per-message ack, lock or delivery counter, so one failing record stalls its partition unless the application parks it in a retry or dead-letter topic it builds itself.
- Exactly-once is scoped to read-process-write inside Kafka (transactional producer plus `read_committed` consumers, or Kafka Streams). Writes to databases or APIs still need the idempotent consumer in section 3 or offsets stored alongside the output.
- Share groups (the share consumer) give queue-like consumption on a topic: more consumers than partitions, per-record acknowledgement, a time-limited acquisition lock (default 30 s, `share.record.lock.duration.ms`) with accept, release, reject and renew outcomes, and counted delivery attempts. Treat them as a queue without per-key ordering; confirm client and broker support before depending on them.

### Amazon SQS
- Standard queues: at-least-once, best-effort ordering; duplicates can occur even while a message is invisible. FIFO queues: ordered within `MessageGroupId`, deduplicated within a 5-minute interval using an explicit `MessageDeduplicationId` or content-based deduplication (SHA-256 of the body).
- Visibility timeout default 30 s, range 0 s to 12 h. The 12 h ceiling counts from the first receive and is not reset by `ChangeMessageVisibility`; use `ChangeMessageVisibility` as a heartbeat for long work, or set it to 0 to release a message immediately.
- Retention default 4 days, range 60 s to 14 days. Maximum message size 1 MiB; the Extended Client Library stores larger payloads (up to 2 GB) in S3 and sends a pointer. Delay queues 0-15 minutes. Batch operations take up to 10 messages.
- In-flight limits: roughly 120,000 for standard queues (short polling returns `OverLimit`; long polling returns no messages). FIFO throughput without high-throughput mode is 300 transactions per second per API action (3,000 messages per second with batches of 10); high-throughput FIFO reaches much higher regional quotas - read the current quota page.
- `MessageGroupId` is required on FIFO queues (up to 128 characters); on standard queues it is optional and enables fair-queue behaviour across tenants.

### Google Cloud Pub/Sub
- Default delivery is at-least-once. Ack deadline default 10 s, range 10-600 s; extend with `ModifyAckDeadline` (client libraries do lease management automatically up to a configured maximum).
- Message retention default 7 days (10 minutes to 31 days); unacknowledged messages retained more than a day are billed. Subscriptions expire after 31 days of inactivity by default.
- Retry policy is immediate redelivery by default; exponential backoff can be configured (minimum default 10 s, maximum up to 600 s).
- Exactly-once delivery is a subscription property that applies to pull and StreamingPull subscribers only (not push or export subscriptions), within a single cloud region, keyed by Pub/Sub message ID. Subscribers must use ack-with-response and treat a failed ack (for example an expired ack ID) as "will be redelivered". Subscribers connecting through different regions can still see duplicates; use locational endpoints. It does not deduplicate two publishes of the same business event.
- Subscription filters work on attributes only and cannot be changed after creation.

### Azure Service Bus
- Receive modes: ReceiveAndDelete (message is gone once handed over; lost if the client fails) and PeekLock (message locked for the entity's lock duration, then Complete, Abandon, DeadLetter or Defer).
- Lock duration default 1 minute, maximum 5 minutes; renew explicitly or with automatic lock renewal for longer work. Locks are lost on service or OS updates, entity property changes, client disconnects and session idle timeout; a lost lock surfaces as `MessageLockLostException`/`SessionLockLostException` and does not increment the delivery count. The service closes idle connections after 10 minutes, which also releases locks.
- Max delivery count default 10; exceeding it moves the message to the dead-letter subqueue with reason `MaxDeliveryCountExceeded`. This cannot be disabled, only raised.
- Duplicate detection (Standard and Premium tiers, not Basic) tracks application-set `MessageId` within a window: default 10 minutes, minimum 20 s, maximum 7 days. A duplicate send reports success and is silently dropped. With partitioning, uniqueness is `MessageId` plus partition key. Larger windows reduce throughput.
- Sessions (Standard and Premium) give FIFO per `SessionId`; a session receiver holds an exclusive lock on all current and future messages of that session. Once sessions are enabled on an entity, every message must carry a session ID. Session state holds up to one message size (256 KB Standard, 100 MB Premium) and persists until cleared.
- Quotas to plan against: message size 256 KB on Basic/Standard; Premium up to 100 MB per message over AMQP (default entity maximum 1 MB) and 1 MB per batch; 5,000 concurrent receive requests per entity; 100 messages per transaction; message ID and session ID up to 128 characters.

## 3. Idempotent consumer

Every broker above can redeliver: after a lock or visibility expiry, a lost ack, a consumer crash after side effects but before ack, a publisher retry after an unconfirmed send, or a DLQ redrive. Design the handler so that processing the same message twice has the same effect as once.

Pattern (inbox table in the same transaction as the side effect):
```sql
-- Business key, not broker message id, when the publisher may resend a new copy
INSERT INTO inbox (consumer, message_key, received_at)
VALUES (:consumer, :message_key, now())
ON CONFLICT (consumer, message_key) DO NOTHING;
-- If 0 rows inserted: already processed -> ack and return.
-- Else: apply side effect in the same transaction, commit, then ack.
```

Choosing the key:
- Broker-assigned ids (SQS `MessageId`, Pub/Sub message ID, RabbitMQ delivery tag) change when a publisher retries or a DLQ is redriven (SQS redrive assigns a new message ID). Use a producer-assigned business key (order id plus event type plus version) carried in a header or attribute.
- Set the same key as SQS FIFO `MessageDeduplicationId` or Service Bus `MessageId` so broker-side deduplication and consumer-side deduplication agree.
- Keep inbox rows longer than the maximum redelivery horizon: queue retention plus DLQ retention plus the longest redrive delay you allow.

Where a transactional inbox is impossible (external API side effects), pass an idempotency key to the downstream API and record the outcome before acking. See [Consistency and delivery](consistency-and-delivery.md) for the outbox side.

Ack ordering:
1. Process and commit side effects.
2. Then ack, complete or delete.
3. If the ack fails, assume redelivery and rely on idempotency; do not re-run side effects in the error handler.

## 4. Poison messages and dead-lettering

A poison message fails every attempt and, without a limit, consumes capacity forever or blocks an ordered group.

| Broker | Attempt limit | Where failures go | Notes |
|---|---|---|---|
| RabbitMQ quorum queue | `delivery-limit` policy key; default 20 since 4.0; `-1` disables (not advised) | Dropped, or dead-lettered if a DLX is configured | From 4.3 only real failures count (`basic.reject`, consumer crash, AMQP 1.0 rejected or modified with delivery-failed). `basic.nack` with requeue no longer counts, so use `basic.reject` for handler failures you want counted |
| RabbitMQ dead-lettering | n/a | DLX exchange | Default strategy is at-most-once. At-least-once dead-lettering needs `dead-letter-strategy=at-least-once` with `overflow=reject-publish` on quorum queues, and can produce duplicates in the target |
| SQS | Redrive policy `maxReceiveCount` | DLQ in the same account and region, same queue type | Standard queues: retention counts from the original enqueue, so DLQ retention should exceed source retention. FIFO DLQs break ordering - avoid when exact order matters |
| Pub/Sub | Max delivery attempts, default 5, range 5-100; the count is best-effort | Dead-letter topic | The Pub/Sub service agent needs publisher on the dead-letter topic and subscriber on the source subscription |
| Service Bus | MaxDeliveryCount, default 10 | `$deadletterqueue` subqueue (automatic, cannot be deleted) | DLQ messages never expire and are never cleaned up automatically; TTL expiry dead-letters only if enabled |
| Kafka consumer group | None at the broker | Application-owned retry and dead-letter topics | The consumer must count attempts (for example in a header) and commit past the parked record; otherwise the partition stalls. Share groups count attempts and support an explicit reject |

Procedure:
1. Classify errors in the handler: transient (timeouts, 5xx, throttling) are retried with backoff; permanent (schema violation, failed validation, missing referenced entity after a bounded wait) are dead-lettered immediately with a reason. Service Bus `DeadLetterMessageAsync` takes a reason and description; RabbitMQ adds `x-death` headers; for SQS and Pub/Sub put the reason in your logs keyed by the business key.
2. Use broker-side delay between attempts where available: Pub/Sub exponential backoff retry policy; RabbitMQ 4.3+ delayed retry (`delayed-retry-type`); SQS by setting visibility timeout on failure via `ChangeMessageVisibility`; Service Bus by scheduling a copy or deferring.
3. Alert on DLQ depth greater than zero and on age of the oldest DLQ message, not only on rate.
4. Redrive only after the cause is fixed. SQS `StartMessageMoveTask` moves messages back (velocity up to 500 messages per second, new message IDs and enqueue time, interleaved with new traffic, no filtering). Service Bus and Pub/Sub need a small redrive tool; a resubmitted Service Bus session message loses its position relative to the session.
5. Record each redrive (who, why, count) because redriven messages will be processed with today's code against today's state.

## 5. Ordering

- Global order across all messages and high throughput are mutually exclusive. Pick the smallest ordering scope the business needs (per account, per order, per device).
- SQS FIFO: while any message of a group is in flight, later messages of that group are not delivered. One slow message stalls its group until processed, deleted or its visibility expires.
- Pub/Sub ordering keys: enable ordering on the subscription and publish from the same region; ordering key up to 1 KB and publish throughput is limited per key (about 1 MBps). If a message is redelivered, all later messages for that key are redelivered too. With a dead-letter topic, ordering becomes best-effort. Ordering raises latency and lowers publish availability; do not enable it with Dataflow.
- Service Bus sessions: order per session; a dead-lettered or abandoned message is redelivered until MaxDeliveryCount, after which the session continues with later messages.
- RabbitMQ: a single queue with one consumer and prefetch 1 is ordered but serial; with several consumers or requeues order is not preserved. Use single active consumer per queue, consistent-hash exchange to several queues, or super streams for partitioned order.
- Defensive pattern regardless of broker: carry a per-entity version or sequence number and make the consumer reject or park out-of-order updates (`UPDATE ... WHERE version = :expected - 1`). This survives redrives and multi-region duplicates that broker ordering cannot.

## 6. Backpressure and flow control

| Lever | RabbitMQ | SQS | Pub/Sub | Service Bus |
|---|---|---|---|---|
| Bound in-flight work per consumer | `basic.qos` prefetch | `MaxNumberOfMessages` (1-10) per receive and worker pool size | Client flow control (max outstanding messages/bytes) | Prefetch count and max concurrent calls |
| Bound queue growth | `x-max-length` / `x-max-length-bytes` with `overflow` = `drop-head`, `reject-publish` or `reject-publish-dlx` | Retention only; no max depth | Retention only; quotas per project/region | Entity max size; sends fail with quota exceeded |
| Signal publishers | Connection blocking under memory/disk alarms; `reject-publish` nacks | Throttling errors | Publisher flow control and quota errors | Server busy / quota exceptions |

Practices:
- Size consumer concurrency to the downstream bottleneck (database connections, API rate limits), not to queue depth. Scaling consumers on depth alone moves the overload downstream.
- Bound publisher in-flight sends: async publishers without a semaphore or flow-control setting buffer unboundedly. Microsoft explicitly warns against fire-and-forget async sends to Service Bus.
- For RabbitMQ, the default overflow mode `drop-head` silently discards the oldest ready messages. `reject-publish` and `reject-publish-dlx` (which also dead-letters the rejected message) discard the newest message and, with publisher confirms, send the publisher a `basic.nack` so it can slow down. Unacknowledged messages do not count toward the length limit.
- Keep processing time well below the lock or visibility window, or extend it with a heartbeat. A handler that takes longer than the lock produces duplicates under load, which raises load further.
- Autoscale on age of oldest message (SQS `ApproximateAgeOfOldestMessage`, Pub/Sub `oldest_unacked_message_age`) as well as depth; age reflects user-visible delay.

## 7. Failure modes and recovery

| Symptom | Likely cause | Recovery |
|---|---|---|
| Same message processed twice under load | Processing exceeds visibility timeout, ack deadline or lock duration | Extend via heartbeat (`ChangeMessageVisibility`, `ModifyAckDeadline`, lock renewal); lower per-consumer batch; idempotent handler |
| RabbitMQ consumer channel closed with `PRECONDITION_FAILED` | Consumer timeout exceeded | Raise timeout for that queue only, or split long work; check consumer was not stuck |
| DLQ fills after a deploy | Code or schema regression classifies all messages as failures | Roll back, then redrive with a recorded change; check DLQ retention before it expires messages |
| One tenant's backlog delays all tenants | Single queue shared by heavy and light producers | SQS fair queues (`MessageGroupId` on standard queues), per-tenant queues or subscriptions, or weighted consumers |
| FIFO group or session stalled | Poison message at head of group; consumer holding a session lock idle | Delivery limit to DLQ; close sessions when idle; alert on per-group age |
| Messages lost on RabbitMQ node failure | Classic (non-replicated) queue or transient messages; auto-ack; no publisher confirms | Quorum queue or stream, persistent messages, publisher confirms, manual ack |
| Service Bus settlement fails with lock lost | Receiver or connection closed before settle; idle timeout; entity updated | Settle before closing; receive again and reprocess (do not retry settlement on the stale message) |
| Pub/Sub duplicates despite exactly-once | Subscribers connected via several regions, push subscription, or publisher resent | Locational endpoint, pull subscription, business-key dedup |
| SQS redrive reorders or duplicates work | Redrive interleaves with new traffic and assigns new message IDs | Version checks in consumer; dedup by business key |
| Kafka consumer lag grows on one partition only | Poison record retried in a loop, or slow handler on a hot key | Park the record in an application retry/dead-letter topic with attempt count, commit past it, alert on parked records |

## 8. Testing and verification

Before go-live, run these against the real broker (emulators differ in timeouts and limits):
1. Duplicate injection: publish the same business event twice and redeliver one message after a forced crash between side effect and ack; assert one side effect.
2. Lock expiry: make the handler sleep beyond the lock or visibility window; assert duplicates are handled and the heartbeat path works.
3. Poison message: publish a malformed message; assert it reaches the DLQ after the configured attempts with a reason, and that other messages (and other ordering groups) keep flowing.
4. Ordering: publish interleaved sequences for several keys with one deliberate failure; assert per-key order and that unrelated keys are not blocked.
5. Backpressure: stop the downstream dependency; assert consumers stop pulling (bounded in-flight), publishers see a bounded error, and recovery drains without overload.
6. Broker failure: restart a RabbitMQ node or fail over the client; assert no confirmed message is lost and unacked messages are redelivered.
7. Redrive drill: move DLQ messages back with the documented tool; assert idempotency and that metrics and audit records capture it.

Operational verification:
- Dashboards per queue/subscription: depth, age of oldest message, DLQ depth, redelivery rate, consumer count, processing latency.
- Configuration as code (Terraform, Bicep, `rabbitmqctl` policies) with DLQ, delivery limits and retention reviewed together.
- A runbook entry per DLQ stating owner, triage steps and redrive authority.

## 9. Version notes and sources

- RabbitMQ 4.0 removed classic queue mirroring and set the quorum queue default delivery limit to 20. RabbitMQ 4.3 changed delivery-count semantics (requeueing nacks no longer count), restricted consumer timeouts to quorum queues and added delayed retry and strict priorities. RabbitMQ 4.4 added delayed messages via `x-opt-delivery-time` and AMQP 1.0 deferred messages. Sources: https://www.rabbitmq.com/docs/quorum-queues, https://www.rabbitmq.com/docs/confirms, https://www.rabbitmq.com/docs/consumers, https://www.rabbitmq.com/docs/dlx, https://www.rabbitmq.com/docs/streams, https://www.rabbitmq.com/docs/maxlength, https://www.rabbitmq.com/release-information.
- Amazon SQS: https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/quotas-messages.html, https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-visibility-timeout.html, https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-dead-letter-queues.html, https://docs.aws.amazon.com/AWSSimpleQueueService/latest/SQSDeveloperGuide/sqs-fifo-queues.html.
- Google Cloud Pub/Sub (registered as `google-cloud-docs`): https://docs.cloud.google.com/pubsub/docs/subscription-properties, https://docs.cloud.google.com/pubsub/docs/exactly-once-delivery, https://docs.cloud.google.com/pubsub/docs/ordering, https://docs.cloud.google.com/pubsub/docs/dead-letter-topics.
- Azure Service Bus: https://learn.microsoft.com/en-us/azure/service-bus-messaging/message-transfers-locks-settlement, https://learn.microsoft.com/en-us/azure/service-bus-messaging/duplicate-detection, https://learn.microsoft.com/en-us/azure/service-bus-messaging/message-sessions, https://learn.microsoft.com/en-us/azure/service-bus-messaging/service-bus-dead-letter-queues, https://learn.microsoft.com/en-us/azure/service-bus-messaging/service-bus-quotas.
- Apache Kafka 4.4 design documentation (message delivery semantics, transactions, share consumer, replication), registered as `apache-kafka-docs`: https://kafka.apache.org/44/design/design/. Deeper configuration guidance is in the Kafka engineering skill.

## 10. Limitations

- Quotas, throughput figures and tier features for managed services change without version numbers; the numbers here are planning aids, not guarantees. Always confirm in the provider's quota page and test at expected peak.
- Client library behaviour (automatic lease extension, lock renewal, prefetch defaults, retry policies) differs by language and version; check the client actually used.
- Amazon SNS, Amazon MQ, Azure Event Hubs, Azure Storage Queues, NATS, Apache Pulsar, ActiveMQ and Redis Streams are out of scope; the idempotency, poison-message and backpressure guidance applies, but their limits do not.
- Cross-region disaster recovery for brokers (Service Bus geo-replication, RabbitMQ federation/shovel, SQS cross-region forwarding) is not covered in depth; treat it as a separate design with explicit RPO and duplicate handling.
