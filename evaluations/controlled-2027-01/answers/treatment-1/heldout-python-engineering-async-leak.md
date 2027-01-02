# FastAPI service: socket leak, retry storm and partner 429s

## 1. Diagnosis: three problems that feed each other

**1. A new `httpx.AsyncClient()` per request, never closed.** Each `AsyncClient` owns a connection pool, which holds TLS contexts, sockets and buffers. If the client is never closed with `aclose()`, those resources last until garbage collection gets to them, whenever that is. The effects are:
- memory grows steadily;
- file descriptors climb until they hit `ulimit -n` (`OSError: [Errno 24] Too many open files`, failed `accept()` calls);
- there is no connection reuse, so every call pays for a new TCP and TLS handshake, which adds latency and load on both sides.

**2. `asyncio.wait_for(..., 2.0)` as the only timeout.** On timeout, `wait_for` cancels the inner coroutine. That can leave a half-used connection in a client that is never closed. httpx's own timeouts (connect, read, write, pool) are left at their defaults, so there is no per-phase control. The 2 s limit applies to each attempt, not to the whole request.

**3. Up to 5 immediate retries.** With no backoff or jitter, a single user request can send 6 requests to the partner and take 6 × 2 s ≈ 12 s in the worst case. That matches the 9 s p99. When the partner slows down, every worker multiplies its traffic by as much as 6 at the same moment. This is a **retry storm**: the partner protects itself with **429**, the app retries the 429s immediately, and the load gets worse. Retrying non-idempotent calls can also create duplicate side effects.

All of this runs in 4 uvicorn workers, each process with its own leak, so the symptoms grow with load until the fd limit is hit.

## 2. Code changes

**One shared client per worker process, created in the lifespan**, with explicit timeouts and pool limits:

```python
from contextlib import asynccontextmanager
import httpx
from fastapi import FastAPI

PARTNER_LIMITS = httpx.Limits(max_connections=50, max_keepalive_connections=20, keepalive_expiry=30)
PARTNER_TIMEOUT = httpx.Timeout(connect=0.5, read=1.5, write=1.0, pool=0.5)

@asynccontextmanager
async def lifespan(app: FastAPI):
    app.state.partner = httpx.AsyncClient(
        base_url=settings.partner_url, timeout=PARTNER_TIMEOUT, limits=PARTNER_LIMITS,
    )
    try:
        yield
    finally:
        await app.state.partner.aclose()

app = FastAPI(lifespan=lifespan)
```

`max_connections=50` per worker caps load at about 200 concurrent connections to the partner across 4 workers. Agree this number with the partner's rate limits. A full pool fails fast through the `pool` timeout instead of queueing without limit.

**Bounded retries with an overall deadline, backoff with full jitter, and respect for `Retry-After`:**

```python
import asyncio, random
import httpx

RETRYABLE = {429, 502, 503, 504}

async def call_partner(client: httpx.AsyncClient, path: str, *, deadline_s: float = 3.0, max_attempts: int = 3) -> httpx.Response:
    loop = asyncio.get_running_loop()
    end = loop.time() + deadline_s
    for attempt in range(1, max_attempts + 1):
        try:
            async with asyncio.timeout_at(end):          # overall budget, Python 3.11+
                resp = await client.get(path)
            if resp.status_code not in RETRYABLE:
                return resp
        except (httpx.ConnectError, httpx.ReadTimeout, httpx.PoolTimeout) as err:
            if attempt == max_attempts:
                raise PartnerUnavailable() from err
            resp = None
        except TimeoutError as err:                      # overall deadline reached
            raise PartnerUnavailable() from err
        if attempt == max_attempts:
            break
        retry_after = _parse_retry_after(resp) if resp is not None else None
        delay = retry_after if retry_after is not None else random.uniform(0, min(2.0, 0.1 * 2 ** attempt))
        if loop.time() + delay >= end:
            break
        await asyncio.sleep(delay)
    raise PartnerUnavailable()
```

- Retry only idempotent operations (GET, or POST with an idempotency key the partner honours).
- Do not retry 4xx errors other than 429.
- `_parse_retry_after` caps the wait and returns `None` if the header is invalid.
- Add a **retry budget or circuit breaker**: for example, stop retrying when more than 10% of recent calls have been retries, or open the breaker after N consecutive failures. This stops the app from amplifying load while the partner is degraded.
- Map `PartnerUnavailable` to a fast 503 or a cached or degraded response.
- Add a **concurrency cap** (`asyncio.Semaphore`, or `Depends(..., max_concurrency=N)` on a shared dependency) so excess requests queue briefly inside the app instead of piling up on the partner.
- Keep `CancelledError` propagating. Do not catch `BaseException`.

## 3. Configuration changes

- **File descriptor limit.** Raise `LimitNOFILE` / `ulimit -n` to something sensible (for example 65,536) to give headroom. This is *not* the fix; the leak fix is.
- **uvicorn settings:**
  - `--timeout-keep-alive` aligned with the proxy;
  - `--timeout-graceful-shutdown` below the platform's termination grace period;
  - `--limit-concurrency` as a backstop against overload.
- **Keep-alive with the partner.** Set `keepalive_expiry` below the partner's or load balancer's idle timeout, so the app does not reuse connections the other side has already closed.
- **Partner contract.** Confirm the rate limit, quota window and semantics with the partner. Set the app's concurrency and retry budget to stay under them.
- **Metrics:** outgoing requests per status code, retries per request, pool wait time, open fds per worker, RSS, and circuit breaker state.

## 4. Verification

**Before deployment:**
1. **Reproduce.** Run a load test (k6 or Locust) against a staging instance using a partner stub that adds latency and returns 429s with `Retry-After`. Record a baseline of RSS, open fds (`ls /proc/<pid>/fd | wc -l`, or `ss -tanp` for ESTABLISHED/TIME_WAIT), p50/p99 and partner requests per user request.
2. **Unit and integration tests with pytest and `httpx.MockTransport` or respx:**
   - timeout → bounded retries → `PartnerUnavailable` within the deadline;
   - 429 with `Retry-After` → honours the delay or gives up within budget;
   - non-retryable 4xx → no retry;
   - `CancelledError` propagates.
   Each test must fail against the old code.
3. **Leak test.** Run with `-W error::ResourceWarning` and `PYTHONASYNCIODEBUG=1` to catch unclosed transports. Compare `tracemalloc` snapshots over 10k requests: memory and fd count should plateau. Use `with TestClient(app)` so the lifespan runs.
4. **Soak test.** Run for 1–2 hours at peak RPS. Fd count should stay flat, bounded by pool limits × workers. Partner requests per user request should be at most 1.1 in normal conditions. p99 should be at most the deadline plus the app's own latency.

**After deployment:**
- Roll out as a canary (one pod or worker group), then increase gradually.
- Watch open fds, RSS slope, partner 429 rate, retry ratio, circuit breaker opens and p99.
- Define rollback triggers: fds growing, 429 rate above baseline, or p99 regressing.
- Review with the partner that their 429 rate has dropped.
- Report the measured before and after figures. Do not claim improvement without them.
