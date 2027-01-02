# Request lifecycle and background jobs

Implementation-level patterns for safe request handling and asynchronous work. Examples use PostgreSQL SQL and Python-like pseudocode; translate to the service's language and data store.

Freshness: SQL was checked against the current PostgreSQL manual (`SKIP LOCKED` needs 9.5 or later); verify against the deployed server version and broker documentation; last reviewed 2026-12.

## 1. Request handler skeleton

Order matters. Each step fails fast and maps to a specific error class.

| Step | Responsibility | Failure mapping |
|---|---|---|
| Decode | Size-limited body read, content-type check, parse | 400 / 413 / 415 |
| Validate | Allow-list schema: types, ranges, enums, string lengths, array caps | 400 / 422 with field errors |
| Authenticate | Verify credential; derive principal and tenant | 401 |
| Authorize | Principal may perform action on *this* resource in *this* tenant | 403, or 404 to avoid revealing existence |
| Idempotency | Look up or reserve idempotency key | Replay stored response, or 409 if in progress / payload mismatch |
| Execute | Domain logic inside a short transaction | 409 on optimistic-lock conflict, 422 on invariant violation |
| Record effects | Outbox/job rows written in the same transaction | 500 (transaction rolls back as a whole) |
| Respond | Map domain result to transport format | 2xx |

Transport adapters should only decode, call one application-service method with typed input plus the principal, and map the result. If a handler contains SQL, business branching and HTTP status logic together, split it.

```python
# Transport layer: no business rules here.
def create_payment_handler(request):
    body = decode_json(request, max_bytes=64_000)
    cmd = CreatePayment.parse(body)                 # raises ValidationError -> 422
    principal = request.state.principal             # set by authentication middleware
    key = request.headers.get("Idempotency-Key")
    result = payments_service.create(principal, cmd, idempotency_key=key)
    return json_response(201, result.to_dict())
```

## 2. Idempotency keys

### Schema
```sql
CREATE TABLE idempotency_keys (
    tenant_id      uuid        NOT NULL,
    key            text        NOT NULL,
    request_hash   bytea       NOT NULL,     -- hash of method, path and canonical body
    state          text        NOT NULL,     -- 'in_progress' or 'completed'
    response_code  integer,
    response_body  jsonb,
    locked_until   timestamptz NOT NULL,
    created_at     timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, key)
);
```

### Algorithm
1. Validate the key format (for example a UUID or bounded-length token). Scope keys by tenant (and optionally principal) so one tenant cannot collide with or probe another.
2. Try to reserve: `INSERT ... VALUES (..., 'in_progress', now() + interval '30 seconds') ON CONFLICT (tenant_id, key) DO NOTHING RETURNING key`.
3. If the insert returned a row, you own the key: run the operation. In the **same transaction** as the business change (when the operation is local), update the row to `completed` with the response.
4. If the insert returned nothing, read the existing row:
   - `request_hash` differs -> reject (the client reused a key for a different request).
   - `completed` -> return the stored response code and body.
   - `in_progress` and `locked_until` in the future -> 409 (or 425/429 per convention) telling the client to retry later.
   - `in_progress` and lock expired -> the previous attempt crashed; take over with a conditional update (`UPDATE ... SET locked_until = ... WHERE locked_until < now()`), then run the operation. This is only safe if the operation itself is retry-safe (for example the external payment call carries the same idempotency key downstream).
5. Expire rows after the documented retention window (commonly 24 hours to a few days) with a scheduled cleanup job.

When the operation calls an external provider, pass a deterministic idempotency key downstream (derived from tenant and key) so a takeover after a crash does not double-charge.

## 3. Transactions

- Keep transactions short: read, decide, write, commit. Never perform HTTP calls, message publishing or file uploads while a transaction is open; they hold locks and connections for unbounded time.
- Protect invariants with the database: unique constraints, foreign keys, check constraints and conditional updates are cheaper and more reliable than application-level checks under concurrency.
- Optimistic concurrency: `UPDATE accounts SET balance = $1, version = version + 1 WHERE id = $2 AND version = $3`; zero rows updated means a concurrent change; reload and retry a bounded number of times or return 409.
- Pessimistic locking (`SELECT ... FOR UPDATE`) for hot rows with high contention; always lock rows in a consistent order to avoid deadlocks.
- Retry the whole transaction on serialization failures or deadlocks (PostgreSQL SQLSTATE 40001 and 40P01), with a small bounded number of attempts.

## 4. Transactional outbox

```sql
CREATE TABLE outbox (
    id            bigserial   PRIMARY KEY,
    aggregate_id  uuid        NOT NULL,
    topic         text        NOT NULL,
    payload       jsonb       NOT NULL,
    created_at    timestamptz NOT NULL DEFAULT now(),
    published_at  timestamptz
);
CREATE INDEX outbox_unpublished ON outbox (id) WHERE published_at IS NULL;
```

Write path (one transaction): business rows plus one outbox row per event. The event payload carries a stable `event_id` that consumers use for deduplication.

Relay loop:
1. Begin; `SELECT ... WHERE published_at IS NULL ORDER BY id LIMIT 100 FOR UPDATE SKIP LOCKED`.
2. Publish each row with a per-message timeout; stop the batch at the first failure.
3. `UPDATE outbox SET published_at = now() WHERE id = ANY($1)` for the published rows; commit.
4. Sleep briefly when the batch is empty (or use LISTEN/NOTIFY as a wake-up hint, not as the source of truth).
5. Delete or archive published rows on a schedule.

Ordering: `SKIP LOCKED` with several relays can reorder events. If per-aggregate ordering matters, partition relays by aggregate hash or use one relay per partition, and publish with the aggregate ID as the partition key.

## 5. Consumer template (at-least-once)

```python
def handle(message):
    event_id = message.headers["event_id"]
    with db.transaction() as tx:
        inserted = tx.execute(
            "INSERT INTO processed_messages (consumer, event_id) VALUES (%s, %s) "
            "ON CONFLICT DO NOTHING",
            ("billing", event_id),
        ).rowcount
        if inserted == 0:
            return ACK                       # duplicate: already applied
        apply_business_change(tx, message.payload)
    return ACK
```

The dedup insert and the business change commit together, so a crash either applies both or neither. If the effect is external (an email), write it to an outbox/job table rather than performing it inside the handler.

### Retry, backoff and dead-lettering
| Setting | Guidance |
|---|---|
| Error classification | Transient (timeouts, 5xx, lock conflicts) -> retry. Permanent (validation failure, unknown schema version, missing referenced entity that will never appear) -> dead-letter immediately. |
| Max attempts | Small and explicit (for example 5-10); unlimited retries turn a poison message into a permanent outage. |
| Backoff | Exponential with full jitter: `sleep = random(0, min(cap, base * 2**attempt))`. |
| Lease / visibility timeout | Longer than p99 processing time; extend with heartbeats for long jobs; the handler must still be idempotent. |
| DLQ record | Original payload, headers, attempt count, last error class and message, consumer version, first and last failure time. |
| Replay | A tool or runbook to inspect and re-drive DLQ messages after a fix, rate-limited. |
| Alerting | Alert on DLQ arrival rate and on consumer lag age, not on individual retries. |

Ordered partitions (for example a Kafka-style log): one poison message blocks the partition. Either dead-letter and continue (accepting a gap that must be reconciled) or pause the partition and page; choose explicitly per topic.

## 6. Scheduled jobs

- Make jobs idempotent and resumable: process in batches with a persisted checkpoint (last processed key), not "all rows since yesterday" in one transaction.
- Guarantee single execution when required with a lease (`UPDATE job_leases SET owner = $1, expires_at = now() + interval '5 minutes' WHERE name = $2 AND expires_at < now()`), or a PostgreSQL advisory lock held for the job's duration.
- Record start, end, items processed, failures and duration; alert when a job has not succeeded within its expected interval (a dead-man's switch), not only when it fails.

## 7. Pagination and bulk operations

Keyset pagination (PostgreSQL), backed by an index on `(tenant_id, created_at DESC, id DESC)`:
```sql
SELECT id, created_at, status
FROM orders
WHERE tenant_id = $1
  AND (created_at, id) < ($2, $3)   -- cursor taken from the last row of the previous page
ORDER BY created_at DESC, id DESC
LIMIT 51;                            -- page size + 1 to detect whether a next page exists
```
The row-value comparison matches the index order because both sort keys descend in the same direction; mixing ascending and descending keys needs an expanded `OR` predicate instead.

- Cursor pagination with a deterministic total order (sort key plus unique tiebreaker). Cursors are opaque and validated; never trust a client-supplied cursor to bypass tenant scoping (re-apply the tenant filter on every page).
- Page size: default and maximum enforced server-side (for example default 50, maximum 200).
- Totals: exact `COUNT(*)` on large tables is expensive; return `has_more`, or an estimate, unless exact totals are a real requirement.
- Bulk writes: cap items per request; validate all items first; choose and document atomic (all-or-nothing in one transaction) versus partial success (per-item status array with index, outcome and error). Large bulk jobs become asynchronous jobs with a status resource.
- Use set-based SQL (`INSERT ... SELECT`, `UPDATE ... FROM (VALUES ...)`, `COPY`) instead of row-by-row round trips.

## 8. File handling

| Concern | Practice |
|---|---|
| Size | Enforce a maximum at the proxy and in the application; stream to storage instead of buffering whole files in memory. |
| Type | Allow-list extensions and verify content by inspecting magic bytes server-side; never trust the client content type. |
| Naming | Generate storage keys (UUID); store the original filename only as metadata, sanitised for display. |
| Path safety | Never join user input into filesystem paths; if unavoidable, resolve the path and verify it stays under the base directory. |
| Archives | Limit entry count, total uncompressed size and compression ratio; reject absolute paths and `..` entries. |
| Access | Serve through an authorization check or short-lived signed URLs; set `Content-Disposition: attachment` for untrusted content. |
| Processing | Image/document conversion runs in a sandboxed worker with CPU, memory and time limits. |
| Scanning | Malware scanning before the file becomes available to other users where the threat model requires it. |

## Outbox relay

Transactional outbox relay: concurrent relays claim unpublished rows with `FOR UPDATE SKIP LOCKED` (PostgreSQL 9.5+), publish, then set `published_at` in the same transaction. Consumers must still deduplicate: a crash after publish and before commit republishes.

## Idempotency mechanism choice

- Create with a client-supplied identifier (PUT /orders/{client_id}) or a unique business key -> rely on a unique constraint and return the existing resource on conflict.
- POST with side effects (payment, email) -> idempotency key table storing a request fingerprint and the final response; reject reuse of a key with a different payload (HTTP 409 or 422, per your API convention).
- Consumer handlers -> processed-message table keyed by message ID, or conditional writes (`UPDATE ... WHERE version = $n`).
