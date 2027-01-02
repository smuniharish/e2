# Runtime operations

Timeouts, resource pools, caching, shutdown, health probes, logging, configuration, tenant isolation and troubleshooting for backend services.

Freshness: verify platform defaults (for example Kubernetes probe and termination settings, driver pool defaults) against current product documentation; last reviewed 2026-12.

## 1. Timeouts and deadline budgets

Every blocking operation needs a bound. The common unbounded ones:

| Operation | Timeout to set |
|---|---|
| Outbound HTTP/gRPC | Connect timeout, overall request timeout (or per-call deadline) |
| Database | Pool acquisition timeout, statement timeout (`SET statement_timeout` in PostgreSQL, per role or per transaction), lock timeout |
| Cache / key-value store | Connect and command timeout; treat cache timeout as a miss, not an error |
| Message broker | Publish acknowledgement timeout, consumer poll timeout |
| Inbound server | Header read timeout, body read timeout, idle keep-alive timeout, maximum handler duration |

Deadline propagation: the edge assigns a deadline (for example 2 s for an interactive request). Each hop subtracts elapsed time and passes the remainder (gRPC deadlines do this natively; for HTTP propagate a header or context value). A downstream call should not start if the remaining budget is below its typical latency; fail fast instead.

Ordering rule: an inner timeout must be shorter than the outer one. If a client gives up at 5 s while the server keeps working for 30 s, every client retry adds another 30 s of server work.

Retries:
- Exponential backoff with jitter; cap attempts (2-3 for interactive paths).
- Retry budget: allow retries only while retries are below a fraction (for example 10%) of total requests, so an outage does not multiply load.
- Honour `Retry-After` on 429 and 503.
- Circuit breaker for a dependency that is failing consistently: fail fast, probe periodically, close when healthy.

Load shedding: bound in-flight requests per instance (a concurrency limiter); when full, reject quickly with 503 or 429 rather than queueing without limit. Unbounded queues convert overload into latency for everyone.

## 2. Connection pools

- Total connections = instances x pool size per instance x processes per instance. Keep this under the database's connection limit minus headroom for administration, migrations and replication. Use a server-side pooler (for example PgBouncer in transaction mode) when the product of these numbers is too large; verify that features such as session-level prepared statements, advisory locks and `SET` (non-`LOCAL`) behave correctly under transaction pooling.
- Estimate needed concurrency with Little's law: connections in use ~= queries per second x average query duration in seconds. 500 queries/s at 4 ms needs about 2 busy connections; a pool of 10 gives headroom. A pool of 100 for that load mostly adds contention on the database.
- Configure acquisition timeout (fail fast when the pool is exhausted), max lifetime (recycle connections before network devices drop them), and idle timeout.
- Expose metrics: pool size, in use, waiting callers, acquisition wait time. Pool wait time rising is an early saturation signal.
- One pool per dependency (bulkhead); a slow reporting query should not starve checkout.

## 3. Caching

Choosing an approach:

| Situation | Approach |
|---|---|
| Read-heavy, tolerant of seconds of staleness | Cache-aside with TTL plus jitter |
| Must reflect writes immediately | Invalidate after commit, or do not cache |
| Expensive recompute, many concurrent misses | Single-flight request coalescing, or soft TTL with background refresh |
| Per-user or per-tenant data | Key includes tenant and principal scope; never share across tenants |

Cache-aside read path:
```python
def get_product(tenant_id, product_id):
    key = f"v3:product:{tenant_id}:{product_id}"   # version prefix allows mass invalidation
    cached = cache.get(key)                          # timeout -> treat as miss
    if cached is not None:
        return deserialize(cached)
    product = repo.load(tenant_id, product_id)
    cache.set(key, serialize(product), ttl=300 + random.randint(0, 60))  # jitter avoids synchronized expiry
    return product
```
Rules:
- Invalidate (delete) after the write transaction commits, not before; deleting before commit lets a concurrent reader repopulate the old value.
- Even with invalidation, keep a TTL as a safety net for missed invalidations.
- Stampede protection: coalesce concurrent misses for one key in-process (single-flight), use a short distributed lock for expensive recomputation, or serve stale while one worker refreshes.
- Negative caching (caching "not found") needs a short TTL and must be invalidated on create.
- Never cache responses that depend on authorization without including the authorization scope in the key.
- Serialize with a data-only format (JSON, MessagePack, protobuf); never use native object serialization for cache values that another process could write.
- Bound in-process caches by size (LRU) and measure hit ratio; a cache with low hit ratio is pure overhead.

## 4. Graceful shutdown

Sequence on SIGTERM:
1. Mark the instance not ready (readiness returns 503).
2. Wait long enough for load balancers and service discovery to stop routing new traffic (on Kubernetes, endpoint removal is asynchronous; a short `preStop` delay or an in-process sleep of a few seconds covers propagation).
3. Stop accepting new connections; let the HTTP server finish in-flight requests; close idle keep-alive connections.
4. Stop consumers from fetching new messages; finish or release (nack/return to queue) in-progress messages before the lease expires.
5. Wait for background tasks with a deadline; cancel what remains.
6. Flush logs, metrics and traces.
7. Close database pools and broker connections; exit 0.

The whole sequence must fit inside the platform grace period (Kubernetes `terminationGracePeriodSeconds`, 30 s by default; verify), after which the process is killed. Make sure the application process actually receives the signal (run as PID 1 with signal handling, or use a minimal init) and that shell wrappers forward it (`exec` the server in entrypoint scripts).

## 5. Health endpoints

| Probe | Question | Checks | Failure consequence |
|---|---|---|---|
| Startup | Has initialisation finished? | Migrations checked, caches warmed, config loaded | Delays liveness and readiness checks |
| Liveness | Is the process wedged? | Event loop or worker pool can respond; optional internal watchdog | Process restarted |
| Readiness | Should this instance get traffic now? | Not draining; critical dependencies reachable (cached result, short timeout) | Removed from load balancing, not restarted |

Guidance:
- Liveness must not check shared dependencies; a database outage would otherwise restart the whole fleet and add a thundering herd on recovery.
- Readiness dependency checks should be cheap (connection ping, not a heavy query) and cached for a few seconds, so probe traffic does not load the dependency.
- Consider whether failing readiness on a dependency outage helps: if every instance depends on the same database, all become unready and the service returns load-balancer errors instead of a meaningful degraded response. Often only *local* readiness (started, not draining, pool initialised) belongs in readiness, while dependency health is exposed as metrics.
- Health endpoints should not expose versions, hostnames or dependency details to the public internet; serve them on an internal port or path.

## 6. Structured logging and correlation

- Emit one JSON object per line to stdout; let the platform ship logs.
- Standard fields: timestamp (UTC, RFC 3339), level, service, version, environment, message, `trace_id`/`span_id` or `correlation_id`, `tenant_id`, route or operation, outcome, duration in ms, error class.
- Accept an inbound correlation or `traceparent` header only in a validated format and length; generate a new ID otherwise; propagate it on all outbound calls and message headers.
- Log events, not narratives: one summary line per request and per job attempt, plus warnings and errors with context. Avoid per-row logging in loops.
- Security events to log: authentication success and failure, authorization denials, input validation failures at abnormal rates, privilege changes, data exports, configuration changes.
- Never log secrets, tokens, session IDs, passwords, full card numbers or unnecessary personal data; mask or hash identifiers where linkage is needed. Encode or strip control characters (CR/LF) from untrusted values to prevent log injection.

## 7. Configuration

- Read configuration from the environment (or mounted files for secrets), parse it once at startup into a typed, immutable settings object, validate every key (type, range, required), and fail startup with a clear message naming the bad key but not its value.
- The same build artifact runs in every environment; only configuration differs.
- Keep tunables few. Every option is untested surface; prefer sensible derived defaults over knobs.
- Secrets come from a secret manager or mounted secret files, never from source, images or logs. Support rotation (re-read or reconnect) where the secret lifetime requires it.
- Dynamic configuration and feature flags: validate before applying, roll out gradually, keep a fast revert path, and log the effective change.

## 8. Tenant isolation in shared databases

Isolation models:
- Shared tables with `tenant_id` plus enforced query scoping (and database row-level security as defence in depth): cheapest, highest blast radius if a filter is missed.
- Schema per tenant: stronger separation, migration fan-out cost.
- Database or cluster per tenant: strongest isolation and noisy-neighbour protection, highest cost; choose for regulated or very large tenants.

Defence in depth for shared-table multi-tenancy:
1. The repository layer requires a tenant context argument for every query; there is no unscoped query method.
2. Composite keys or indexes lead with `tenant_id`; foreign keys include `tenant_id` so cross-tenant references are impossible.
3. PostgreSQL row-level security as a backstop:
```sql
ALTER TABLE orders ENABLE ROW LEVEL SECURITY;
ALTER TABLE orders FORCE ROW LEVEL SECURITY;   -- apply to the table owner too
CREATE POLICY tenant_isolation ON orders
    USING (tenant_id = current_setting('app.tenant_id')::uuid)
    WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid);
```
   Set the tenant per transaction with `SELECT set_config('app.tenant_id', $1, true)` (transaction-local, safe with pooled connections). The application role must not be a superuser or have `BYPASSRLS`.
4. Cache keys, object-storage prefixes, search indexes and message partitions carry the tenant.
5. Per-tenant rate limits and quotas protect against noisy neighbours.
6. Automated negative tests: for every endpoint, a request with tenant A's credential and tenant B's resource ID must fail.

## 9. Troubleshooting

- **Latency rises with no CPU increase**: check pool wait time, lock waits and downstream latency before scaling out; more instances can worsen database connection pressure.
- **Queue lag grows**: compare processing rate with arrival rate; look for a poison message, a slow downstream, or concurrency capped below need; check for repeated redeliveries of the same IDs.
- **Intermittent duplicates**: correlate message IDs and idempotency keys in logs; look for lease expiry, client timeouts shorter than server processing, and retries in both the client library and application code.
- **Memory growth**: unbounded in-process caches, request bodies read fully into memory, or result sets loaded without limits; use bounded caches and streaming.

## Failure recovery

code and configuration changes roll back by redeploying the previous artifact or flipping the flag; schema changes stay reversible only when done as expand-migrate-contract, with the destructive contract step (dropping columns or tables) run last, after a verified backup. DLQ messages are re-driven after a fix; a mistaken bulk update needs a compensating change from an audit trail or backup. External side effects already emitted (charges, emails, webhooks) cannot be recalled - issue compensating actions (refund, correction notice) through the owning process and record the incident.

## Health endpoints

- `GET /livez` -> 200 if the process can still make progress (event loop or worker pool responsive). No dependency checks: a database outage must not restart every instance.
- `GET /readyz` -> 200 only when startup is complete, the process is not draining, and critical dependencies are reachable (cached check, short timeout). 503 during drain.

## Service boundaries

| Signal | Prefer modular monolith | Prefer separate service |
|---|---|---|
| Team size and ownership | One or few teams share the code | Independent teams need independent release cadence |
| Consistency needs | Cross-entity transactions are common | Bounded context with its own data and few cross-boundary invariants |
| Scaling profile | Uniform load | One component has very different scaling, runtime or isolation needs |
| Operational maturity | Limited tracing, deployment automation, on-call | Mature CI/CD, tracing and service ownership in place |

A distributed monolith (services that deploy together and share a database) has the costs of both and the benefits of neither.

## Failure mode catalogue

Each entry reads symptom -> cause -> fix.

- Duplicate charges or emails after a client retry -> non-idempotent POST with side effects -> idempotency key table or unique business key.
- Event published for a rolled-back transaction, or never published -> dual write -> transactional outbox.
- Consumer stuck on one message forever -> no attempt limit or DLQ -> bounded retries with backoff, then dead-letter.
- Message processed twice concurrently -> visibility timeout shorter than processing time -> extend the lease with heartbeats or shorten the work; keep the handler idempotent anyway.
- Pool exhaustion and cascading latency -> slow query or network call held inside a transaction, or pool too small for concurrency -> move calls out of transactions, add an acquisition timeout, size the pool.
- Request threads hang during a dependency incident -> missing timeouts -> timeouts on connect, read, pool acquire and statement.
- Retry storm -> retries at several layers without jitter or budget -> single retry layer, jitter, retry budget, honour Retry-After.
- Cross-tenant data leak -> query missing a tenant filter, or cache key without tenant -> centralised scoping, row-level security, tenant in cache keys, negative tests.
- Deep OFFSET pages time out -> every skipped row is scanned -> keyset pagination.
- Instances restarted during a database outage -> liveness checks dependencies -> dependency checks only in readiness.
- 502s on every deploy -> process exits on SIGTERM before the load balancer deregisters it -> fail readiness, wait, drain, then exit.

## Retry decision

Retry only when the operation is idempotent (or protected by an idempotency key), the error is transient (timeouts, 503, 429 with Retry-After, connection reset) and the remaining deadline allows it. Retry at one layer only to avoid multiplicative amplification.
