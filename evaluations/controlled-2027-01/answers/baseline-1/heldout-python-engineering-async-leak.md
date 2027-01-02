# FastAPI + httpx: memory growth, socket exhaustion, 9 s p99 and 429s

## Diagnosis

There are several compounding causes:

1. **A new `httpx.AsyncClient()` per request, never closed.**
   - Each client owns a connection pool (httpcore), SSL context and transport.
   - An unclosed client keeps its sockets open until garbage collection happens to finalise it, which is not prompt and not guaranteed while references remain.
   - Result: memory growth from pools, SSL contexts (creating an SSL context costs tens of ms of CPU and memory), buffers and sockets in ESTABLISHED or CLOSE_WAIT state. This leads to `EMFILE`, "too many open files", at the ulimit.
   - There is no connection reuse, so every call pays TCP and TLS handshakes. This raises latency and the partner's connection load.
2. **`asyncio.wait_for(..., 2.0)` as the only timeout.**
   - Cancellation interrupts the request mid-flight. A cancelled in-flight connection may not be returned or closed cleanly, which leaks more.
   - The partner may still process the request, so a retry duplicates work. Non-idempotent calls can cause double effects.
   - httpx's own timeouts (connect, read, write, pool) are not configured. The default is 5 s, which is inconsistent with the 2 s timeout.
3. **Up to 5 immediate retries with no backoff or jitter.**
   - Under partner slowness this amplifies load up to 6×, a retry storm. The partner responds with **429**. The service treats that as another failure and retries again, a positive feedback loop.
   - Worst-case handler time is about 6 × 2 s plus handshakes, which matches the **9 s p99**.
   - The service does not honour `Retry-After`.
4. **No concurrency limit.** With 4 workers each accepting unbounded concurrent requests, outbound concurrency is unbounded.
5. If any sync code or CPU-heavy SSL context creation runs in the event loop, that adds latency.

## Code changes

Use a single shared client per worker, created in lifespan:

```python
from contextlib import asynccontextmanager
import asyncio, random
import httpx
from fastapi import FastAPI, Request, HTTPException

TIMEOUT = httpx.Timeout(connect=0.5, read=1.5, write=1.0, pool=0.5)
LIMITS = httpx.Limits(max_connections=50, max_keepalive_connections=20, keepalive_expiry=30)

@asynccontextmanager
async def lifespan(app: FastAPI):
    app.state.partner = httpx.AsyncClient(
        base_url="https://partner.example.com",
        timeout=TIMEOUT, limits=LIMITS, http2=False,
    )
    app.state.partner_sem = asyncio.Semaphore(40)
    try:
        yield
    finally:
        await app.state.partner.aclose()

app = FastAPI(lifespan=lifespan)

RETRYABLE = {429, 502, 503, 504}

async def call_partner(request: Request, path: str, *, attempts: int = 3, budget: float = 3.0):
    client: httpx.AsyncClient = request.app.state.partner
    loop = asyncio.get_running_loop()
    deadline = loop.time() + budget
    for attempt in range(attempts):
        try:
            async with request.app.state.partner_sem:
                resp = await client.get(path)
            if resp.status_code not in RETRYABLE:
                resp.raise_for_status()
                return resp.json()
            retry_after = resp.headers.get("Retry-After")
            delay = float(retry_after) if retry_after and retry_after.isdigit() else None
        except (httpx.TimeoutException, httpx.TransportError):
            delay = None
        if attempt == attempts - 1:
            break
        delay = delay if delay is not None else min(1.0, 0.1 * 2 ** attempt) * random.random()
        if loop.time() + delay >= deadline:
            break
        await asyncio.sleep(delay)
    raise HTTPException(status_code=503, detail="partner unavailable")
```

Key points:
- **Lifecycle-managed shared client.** One pool per worker process, closed on shutdown. The rule "no client per request" is also enforced in code review, optionally with a lint rule.
- **Native httpx timeouts** replace `wait_for`. If an overall deadline is still needed, use `asyncio.timeout()` at the outer level, and keep the client's own timeouts shorter.
- **Bounded retries:** exponential backoff with full jitter, an overall time budget, and `Retry-After` honoured. Retry only idempotent requests, or use idempotency keys. Give up instead of hammering on 429.
- **Concurrency cap** (semaphore or pool limits) sized to the partner's rate limit divided by the number of workers and instances. Optionally add a client-side token-bucket rate limiter.
- **Circuit breaker**: open after N consecutive failures, fail fast or serve from cache, then half-open probes. This protects the latency SLO and the partner.
- **Fallback behaviour**: return 503 with `Retry-After`, or degraded or cached data, rather than blocking the user for 9 s.

## Configuration changes

- Set the ulimit (`nofile`) appropriately, for example 65 536, as a safety margin. It is **not** the fix.
- uvicorn: 4 workers is fine. Set `--timeout-keep-alive` and `--limit-concurrency` for backpressure, and configure graceful shutdown so lifespan closes the client.
- Agree the rate limit with the partner and configure the limits to match it across all replicas. Total outbound concurrency = per-worker limit × workers × pods.
- Keep TLS verification on. Reusing one client also reuses its SSL context.

## Verification

**Before deploying:**
- **Reproduce** in staging with a load test (Locust or k6) against a partner stub, for example WireMock or toxiproxy, that injects latency, timeouts and 429s with `Retry-After`.
- Baseline on the old code:
  - RSS over time
  - open file descriptors (`ls /proc/<pid>/fd | wc -l`)
  - sockets (`ss -tanp`: ESTABLISHED, CLOSE_WAIT and TIME_WAIT counts)
  - p50/p99 latency
  - outbound request rate versus inbound rate (the retry amplification factor)
- Use **tracemalloc** or memray to confirm that the allocation growth comes from httpx/ssl objects. Run Python with `-X dev` or `PYTHONASYNCIODEBUG=1` and turn on `ResourceWarning`s ("unclosed client").
- Unit tests with `httpx.MockTransport` or respx:
  - backoff and jitter are applied
  - the maximum attempt count is respected
  - `Retry-After` is honoured
  - non-idempotent requests are not retried
  - the client is closed in lifespan shutdown
- Rerun the same load test on the new code. Expect flat RSS and file-descriptor counts, a bounded connection count (≤ limits × workers), an outbound/inbound ratio close to 1 under normal conditions, and p99 within budget (for example < 2–3 s).
- Run a **soak test** for several hours to confirm there is no slow leak.

**After deploying:**
- Canary a subset of pods. Compare memory, open file descriptors, p99, error rate, 429 rate from the partner, retry count, and circuit-breaker state against the baseline.
- Add dashboards and alerts on: process open file descriptors against the limit, RSS growth slope, outbound retries per request, partner 429 rate, pool wait time (`PoolTimeout`).
- Roll back if the canary metrics regress. Confirm with the partner that 429s have dropped.
