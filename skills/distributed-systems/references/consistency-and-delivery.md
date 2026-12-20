# Consistency and delivery

## 1. Choosing consistency per operation

Work through each read and write path:

1. What invariant does this operation protect? (uniqueness, non-negative balance, no double booking, none)
2. What happens to the user if the read is stale by seconds? by minutes?
3. Can two writers update the same item concurrently? What should win?
4. Does any later step depend on seeing this write (read-your-writes, causal chain)?

| Answer pattern | Guarantee to provide | Typical mechanism |
|---|---|---|
| Invariant across concurrent writers | Linearizable or serializable for that item | Single-leader database with conditional update, `SELECT ... FOR UPDATE`, serializable transaction, consensus-backed store |
| User must see own update | Read-your-writes | Read from leader for a short window after a write, or wait until replica has applied the write's log position |
| Related updates must appear in order (comment after post) | Causal | Same partition, version vectors, or session tokens carrying dependencies |
| Stale reads acceptable, concurrent updates merge | Eventual with convergence | CRDTs (counters, sets), commutative operations, last-writer-wins only when loss is acceptable |

Common anomalies to name explicitly in designs: lost update, dirty read, non-repeatable read, read skew, write skew, phantom, stale read from replica, causality violation (reply visible before the message).

## 2. Idempotency techniques

| Technique | Example | Notes |
|---|---|---|
| Natural idempotence | `SET status = 'shipped'` instead of toggling | Prefer when possible |
| Idempotency key at origin | Client generates UUID per logical operation; server stores outcome | Key must be stable across retries, so generate it before the first attempt |
| Unique constraint | `UNIQUE (order_id, line_no)` or `UNIQUE (payment_intent_id)` | Duplicate insert fails; treat as success if same payload |
| Conditional write / version | `UPDATE ... WHERE id = ? AND version = ?` | Detects concurrent and replayed updates |
| Inbox table | Record processed message IDs in the same transaction as the effect | Retention must exceed maximum redelivery horizon |
| Deterministic IDs | Derive child IDs from parent ID + step | Replayed steps produce the same IDs and collide harmlessly |

Effects outside your database (emails, third-party calls) cannot join your transaction: pass an idempotency key to the third party if supported, or record intent first, then perform, then record completion, and make the reconciliation job safe to rerun.

## 3. Transactional outbox

Schema:
```sql
CREATE TABLE outbox (
  id            uuid PRIMARY KEY,
  aggregate_id  text NOT NULL,
  type          text NOT NULL,
  payload       jsonb NOT NULL,
  created_at    timestamptz NOT NULL DEFAULT now(),
  published_at  timestamptz
);
CREATE INDEX outbox_unpublished ON outbox (created_at) WHERE published_at IS NULL;
```

Relay options:
- Polling relay: select unpublished rows in `created_at` order in small batches, publish, mark published. With several relay instances, use `FOR UPDATE SKIP LOCKED` (PostgreSQL) and accept that cross-aggregate ordering is not guaranteed; preserve per-aggregate order by publishing with the aggregate ID as partition key.
- Change data capture: stream the outbox table from the database log to the broker; lower latency, more infrastructure.

Guarantees: at-least-once publication; duplicates occur if the relay crashes after publishing but before marking. Consumers must deduplicate by event ID. Delete or archive published rows on a schedule.

## 4. Inbox / idempotent consumer

```text
on message m:
  begin transaction
    insert into inbox(message_id, consumer) values (m.id, me) on conflict do nothing
    if not inserted: commit; ack; return        # duplicate
    apply effect using m.payload
  commit
  ack m
```
If the process crashes after commit but before ack, redelivery hits the inbox row and is skipped. Ack before commit would risk loss; avoid it.

For high-volume streams where storing every ID is expensive, deduplicate with per-key sequence numbers: store the last applied sequence per aggregate and skip messages with a sequence less than or equal to it.

## 5. Sagas

Design steps:
1. List the steps, the service that owns each, and its compensating action (cancel reservation, refund payment). Some steps have no compensation (email sent): place them last or make them pivot points after which the saga only moves forward.
2. Define the saga state machine with explicit states, including `compensating` and terminal `failed` states.
3. Make each step and compensation idempotent and retryable.
4. Persist saga state durably (orchestrator database) and drive transitions from durable events.
5. Handle timeouts: a step that does not answer within its deadline is retried or compensated; never left pending forever.
6. Expose intermediate states to users honestly ("payment pending").
7. Provide manual intervention tooling for sagas stuck in non-terminal states.

Example: order placement
| Step | Action | Compensation |
|---|---|---|
| 1 | Create order (pending) | Mark order cancelled |
| 2 | Reserve inventory | Release reservation |
| 3 | Authorise payment | Void authorisation |
| 4 | Confirm order | (pivot: no compensation; later failures handled by refund workflow) |
| 5 | Send confirmation email | none needed (retry until sent) |

Isolation is weak in sagas: other transactions see intermediate states. Use semantic locks (status fields such as `pending`), commutative updates or re-reading values before acting to reduce anomalies.

## 6. Ordering

- Total order across a whole system is expensive; scope ordering to an entity (aggregate) by partitioning on its ID.
- Brokers typically guarantee order within a partition only, and only with a single consumer per partition in a group. Parallelism inside a consumer can break per-key order unless work is keyed to workers.
- Retries with delay can reorder; for strict per-key order, block the key (not the whole partition) until the head message succeeds or is dead-lettered.
- Consumers should still guard with versions: ignore an update whose version is lower than the stored one.
- Dead-letter queues need an owner, alerting and a replay procedure that respects ordering and idempotency.

## 7. Partitioning

| Strategy | Strength | Weakness |
|---|---|---|
| Hash of key | Even spread | Range queries scatter across partitions |
| Range of key | Efficient range scans | Hot spots on sequential keys (timestamps) |
| Directory / lookup | Flexible placement, tenant moves | Extra lookup service to keep consistent |
| Composite (tenant + hash) | Tenant locality with spread | Large tenants still hot |

Checklist:
- [ ] Key keeps each transaction and each ordering requirement inside one partition.
- [ ] Load distribution estimated from real key frequencies; hot keys identified with a mitigation (key salting, splitting, dedicated capacity, caching).
- [ ] Partition count chosen with growth in mind; rebalancing procedure tested (moves are online and throttled).
- [ ] Cross-partition queries identified and either avoided, served by a secondary index or materialised view, or accepted as scatter-gather with timeouts.

## 8. Worked design: preventing double charges

Problem: mobile clients retry payment submission on timeout; the payment service calls an external provider.
1. Client generates an idempotency key when the user taps pay and reuses it on every retry.
2. API stores the key with a `pending` record in the same transaction that creates the payment intent; duplicate keys return the existing intent.
3. Payment service passes a key derived from the intent ID to the provider, so provider-side retries are also deduplicated.
4. Provider callback (webhook) is matched by intent ID and processed through an inbox table.
5. A reconciliation job compares provider settlements with local intents daily and flags mismatches.
6. Tests: concurrent duplicate submissions, timeout after provider success, duplicate webhooks, reordered webhooks.
