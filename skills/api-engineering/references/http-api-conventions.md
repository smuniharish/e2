# HTTP API conventions

Freshness: verify IETF draft status (rate-limit headers, Idempotency-Key) against current IETF datatracker entries; last reviewed 2026-12.

## 1. Resource naming and methods

- Collections are plural nouns: `/v1/customers`, `/v1/customers/{customer_id}/orders`.
- Identifiers are opaque strings, stable for the resource lifetime, never reused, not sequential if enumeration is a concern.
- Keep hierarchy shallow (at most two levels of nesting); use top-level resources with filters for cross-cutting queries.
- Use standard methods before inventing custom ones:

| Operation | Method and path | Success status | Idempotent |
|---|---|---|---|
| List | `GET /v1/orders` | 200 | yes |
| Get | `GET /v1/orders/{id}` | 200 | yes |
| Create | `POST /v1/orders` | 201 with `Location` | no (use Idempotency-Key) |
| Replace | `PUT /v1/orders/{id}` | 200 | yes |
| Partial update | `PATCH /v1/orders/{id}` | 200 | not inherently |
| Delete | `DELETE /v1/orders/{id}` | 204 (or 200 with body) | yes |
| Custom action | `POST /v1/orders/{id}:cancel` or `POST /v1/orders/{id}/cancel` | 200 or 202 | design explicitly |

Pick one custom-action syntax per organisation and apply it everywhere.

Field conventions: one casing style across all APIs; timestamps in RFC 3339 UTC (`2026-12-20T07:04:05Z`); durations and amounts with explicit units (`timeout_seconds`, `amount_minor` plus `currency` in ISO 4217); booleans named as predicates; enums as strings and documented as extensible.

## 2. Status codes

| Code | Use |
|---|---|
| 200 / 201 / 202 / 204 | Success; created; accepted for async processing; success without body |
| 400 | Malformed request (unparseable, wrong types) |
| 401 | Missing or invalid authentication |
| 403 | Authenticated but not permitted |
| 404 | Not found, and also when revealing existence would leak information |
| 409 | Conflict with current state (duplicate unique value, invalid state transition) |
| 412 | Precondition failed (stale `If-Match`) |
| 413 / 414 | Payload or URI too large |
| 415 | Unsupported media type |
| 422 | Semantically invalid content (validation errors) |
| 428 | Precondition required (server demands `If-Match`) |
| 429 | Too many requests (rate limit or quota) |
| 500 | Unexpected server error |
| 502 / 503 / 504 | Upstream failure; temporarily unavailable or overloaded (send `Retry-After` when known); upstream timeout |

Retry guidance for clients: retry 408, 429, 502, 503, 504 and connection failures with backoff and jitter; retry other 5xx only for idempotent requests; never retry 4xx validation or authorization errors unchanged.

## 3. Problem details (RFC 9457)

Members: `type` (URI identifying the problem type; dereferenceable documentation is recommended), `title` (short, stable summary per type), `status` (mirrors the HTTP status), `detail` (human-readable, specific to this occurrence), `instance` (URI for this occurrence). Add extension members as needed, such as a list of field errors, a `retryable` hint or a correlation ID.

Rules:
- Maintain a catalogue of problem types with titles, statuses, causes and client actions.
- Clients branch on `type`, never on `detail` text.
- Never place stack traces, SQL, internal hostnames or secrets in any member.
- Return a correlation or trace ID so support can locate server logs.

## 4. Pagination, filtering and sorting

Cursor pagination contract:
- Request: `page_size` (default and documented maximum, for example 50 and 1000) and `page_token`.
- Response: `items` and `next_page_token` (absent or empty when no more results).
- The token is opaque, tamper-evident or validated, bound to the same filter and sort parameters, and may expire.
- Sort order must be total: add a unique tiebreaker (usually the ID).
- Avoid returning exact total counts on large collections unless cheap; offer an estimate or a separate count endpoint.

Offset pagination (`offset`, `limit`) is acceptable for small, slowly changing collections; deep offsets scan and discard rows and pages shift when rows are inserted.

Filtering: support only filters backed by indexes or bounded scans; document syntax (simple `?status=open&created_after=...` or a structured filter expression); reject unknown filter fields with 400 rather than ignoring them silently.

## 5. Idempotency for unsafe methods

Server algorithm for `Idempotency-Key`:
1. Require the header on non-idempotent creates where duplicates matter (payments, orders, messages).
2. Scope keys per client identity (and per endpoint).
3. In one transaction with the side effect, store: key, client, request fingerprint (hash of method, path and canonical body), status, response body, timestamps.
4. On a repeat with the same fingerprint and completed status, return the stored response.
5. On a repeat while the first request is still in progress, return 409 (or wait briefly) instead of executing twice.
6. On a repeat with a different fingerprint, reject with 422 and a specific problem type; if the header is missing where it is required, return 400. (These codes follow the current IETF draft; 409 is reserved for the in-progress case.)
7. Expire keys after a documented retention window (for example 24 hours) that exceeds client retry horizons.

Where the side effect crosses systems (for example calling a payment provider), pass the key or a derived key downstream so the whole chain is deduplicated.

## 6. Conditional requests and concurrency

- Return a strong `ETag` for resources that can be updated concurrently (a version number or content hash).
- Accept `If-Match` on PUT, PATCH and DELETE; return 412 when it does not match. Return 428 if the API requires preconditions and the client omitted them.
- Use `If-None-Match: *` on PUT-to-create to avoid overwriting an existing resource.
- For reads, `If-None-Match` with the current ETag allows 304 Not Modified to save bandwidth.
- Alternative for non-HTTP transports: include a `version` or `etag` field in the request message and compare server-side.

## 7. Rate limits and quotas

- Identify the client (API key, OAuth client, tenant) and apply limits per identity, plus global protection.
- On limit: 429 with `Retry-After` (seconds or HTTP date) and a problem-details body naming the limit.
- Advertising remaining quota in headers is common; the IETF RateLimit header fields are still a draft at the time of review, so document whatever header names you emit.
- Algorithms: token bucket (allows bursts up to bucket size; common default), sliding window (smoother), concurrency limits (cap in-flight requests for expensive endpoints).
- Quotas (daily or monthly allowances) are business limits; rate limits protect capacity. Report them separately.

## 8. Long-running operations

- Return 202 Accepted with `Location` pointing to an operation resource; include the operation in the body.
- Operation resource fields: `id`, `status` (`pending`, `running`, `succeeded`, `failed`, `cancelled`), timestamps, optional `progress`, `result` reference on success, problem details on failure.
- Support cancellation (`POST /operations/{id}:cancel` or `DELETE`) when the work can be stopped.
- Make the initiating request idempotent so a retried start does not create duplicate operations.
- Recommend polling intervals (or `Retry-After` on the operation GET) and offer a webhook or event for completion.
- Retain completed operations for a documented period.

## 9. Webhooks

Delivery contract:
- Payload envelope: `id` (unique event ID), `type`, `created_at`, `data` (or a reference to fetch current state), `api_version`.
- At-least-once delivery: subscribers deduplicate by event ID.
- Ordering is not guaranteed: include resource versions or timestamps so subscribers can discard stale events, or send thin events and let subscribers fetch current state.
- Retries with exponential backoff and jitter over a documented horizon (for example up to a day); disable endpoints that fail persistently and notify the owner.
- Subscribers should acknowledge quickly with 2xx and process asynchronously.

Security:
- Sign each delivery: HMAC-SHA256 over `timestamp + "." + raw_body` with a per-subscription secret; send signature and timestamp in headers.
- Subscribers verify the signature with a constant-time comparison on the raw body bytes and reject timestamps outside a tolerance window (for example five minutes) to limit replay.
- Support secret rotation by sending signatures for both old and new secrets during rotation.
- Prevent SSRF when users register URLs: allow only https, resolve and block private, loopback and link-local ranges, and re-check on each delivery.

Verification sketch (Python):
```python
import hmac, hashlib, time

def verify(raw_body: bytes, ts_header: str, sig_header: str, secret: bytes, tolerance=300) -> bool:
    ts = int(ts_header)
    if abs(time.time() - ts) > tolerance:
        return False
    expected = hmac.new(secret, f"{ts}.".encode() + raw_body, hashlib.sha256).hexdigest()
    return hmac.compare_digest(expected, sig_header)
```

## 10. Event channels (AsyncAPI)

- Describe channels, message schemas, headers and bindings in an AsyncAPI document versioned with the code.
- Each message carries an event ID, type, schema version, occurrence time and correlation ID.
- Apply the same compatibility rules as HTTP payloads; consumers must tolerate unknown fields.
- Choose a partition key that preserves the ordering consumers need (usually the aggregate ID).
