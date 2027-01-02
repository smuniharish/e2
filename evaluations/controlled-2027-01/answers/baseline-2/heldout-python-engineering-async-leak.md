# FastAPI + httpx: Memory Growth, Socket Exhaustion and Retry Storm

## Diagnosis

The symptoms have three compounding causes. Together they form a feedback loop: slow partner → timeouts → immediate retries → more load and 429s → more timeouts.

### 1. A new `httpx.AsyncClient()` per request, never closed
- Each client owns its own connection pool, SSL context and transport. If it is not closed (`aclose()` or `async with`), its sockets stay open until garbage collection finalises the objects, which is non-deterministic and may never happen promptly under load. Sockets linger in ESTABLISHED or CLOSE_WAIT state, so **file descriptors climb to the ulimit** and you get `OSError: [Errno 24] Too many open files`.
- Every request also pays a new **TCP + TLS handshake**, with no connection reuse. That adds latency and CPU, and creating an SSL context per client is also expensive in memory.
- The leaked clients, pools, buffers and SSL objects account for the steadily growing memory.

### 2. `asyncio.wait_for(..., 2.0)` as the only timeout
- `wait_for` cancels the awaiting task. Cancellation mid-request can leave connections in an undefined state, and without the client being closed those connections are simply abandoned.
- The request may already have reached the partner, so the partner keeps doing the work after you have given up. Calls that aren't idempotent may be **duplicated**.
- httpx has its own granular timeouts (connect/read/write/pool). Use those instead so the transport cleans up properly.

### 3. Immediate retries, up to 5, with no backoff or budget
- One slow request turns into as many as **6 calls**. Each may wait 2 s, so the worst case is about 12 s, which matches the p99 of 9 s.
- Immediate retries multiply load on the partner exactly when it is struggling. The result is a **retry storm**, and the partner responds with **429 rate limiting**.
- With 4 workers, each with unbounded concurrency to the partner, nothing caps the total outbound rate.

## Code changes

### Shared client with lifecycle management (one per worker process)
```python
from contextlib import asynccontextmanager
import httpx
from fastapi import FastAPI, Request

TIMEOUT = httpx.Timeout(connect=1.0, read=2.0, write=2.0, pool=0.5)
LIMITS = httpx.Limits(max_connections=50, max_keepalive_connections=20, keepalive_expiry=30)

@asynccontextmanager
async def lifespan(app: FastAPI):
    app.state.partner = httpx.AsyncClient(
        base_url="https://partner.example.com",
        timeout=TIMEOUT,
        limits=LIMITS,
    )
    try:
        yield
    finally:
        await app.state.partner.aclose()

app = FastAPI(lifespan=lifespan)
```

### Bounded retries with exponential backoff, jitter and Retry-After
```python
import asyncio, random

RETRYABLE = {429, 502, 503, 504}

async def call_partner(client: httpx.AsyncClient, path: str, *, deadline: float = 3.0):
    loop = asyncio.get_running_loop()
    end = loop.time() + deadline
    for attempt in range(3):  # 1 try + 2 retries
        try:
            r = await client.get(path)
            if r.status_code not in RETRYABLE:
                r.raise_for_status()
                return r.json()
            retry_after = r.headers.get("Retry-After")
            delay = float(retry_after) if retry_after and retry_after.isdigit() else None
        except (httpx.ConnectTimeout, httpx.ReadTimeout, httpx.ConnectError, httpx.PoolTimeout):
            delay = None
        if attempt == 2:
            break
        delay = delay if delay is not None else min(2.0, 0.1 * 2 ** attempt) * random.uniform(0.5, 1.5)
        if loop.time() + delay >= end:
            break
        await asyncio.sleep(delay)
    raise PartnerUnavailable()
```
- Retry only **idempotent** requests (GET, or POST with an idempotency key).
- Enforce an **overall deadline** per incoming request. Use `asyncio.timeout()` (3.11+) around the whole operation if needed, not around each attempt.
- Add a **concurrency cap** (`asyncio.Semaphore`, or rely on `max_connections` with a short `pool` timeout) so overload fails fast with 503 instead of queueing.
- Add a **circuit breaker** (for example with `aiobreaker`, or a simple failure-rate window). Open it after sustained failures or 429s and serve a fallback or cached response.
- Optionally use `tenacity` or `stamina` instead of hand-rolled retries.
- Return a clear 503/504 to callers with a `Retry-After` rather than hanging.

## Configuration changes
- **Rate budget:** the partner's limit is shared across **4 workers × N pods**. Divide it to set per-process limits (for example a token bucket), or coordinate through a shared limiter such as Redis if it must be exact.
- **uvicorn:** keep 4 workers and set `--limit-concurrency` and `--timeout-keep-alive` to sensible values. Add `--limit-max-requests` as a temporary safety net only, not as the fix.
- **ulimit:** raising `nofile` (for example to 65 536) is reasonable headroom, but it **doesn't fix** the leak.
- Check the upstream load balancer and gateway timeouts so they exceed the service deadline (about 3–4 s) and clients don't retry on top of the service's own retries.

## Verification

### Before deployment
1. **Reproduce:** run a load test (Locust or k6) against staging with a fake partner (for example a `respx` or WireMock stub) that injects latency (2–5 s) and 429 responses. Record baseline RSS, open FDs (`ls /proc/<pid>/fd | wc -l` or `psutil`), socket states (`ss -tanp`), p50/p99 latency, and outbound request rate.
2. **Unit tests:** the client is created once, with `aclose` called at shutdown (using the lifespan test client); retries stop after N attempts; backoff is respected; a `Retry-After` is honoured; non-idempotent calls aren't retried; the deadline is enforced.
3. **Leak test:** a soak test of 30–60 min at a steady rate. FDs and memory should plateau, and `tracemalloc` snapshot diffs should show no growth in httpx or ssl objects.
4. **Retry-amplification check:** the ratio of outbound partner calls to inbound requests should stay at or below about 1.2 under failure injection.

### Deployment
- Roll out as a canary (one pod) behind a feature flag for the retry policy. Compare against the baseline.
- Add dashboards and alerts for: open FDs per process, RSS, partner call count, retries, 429 rate, circuit-breaker state, pool wait time, and p99 latency.

### After deployment
- Confirm that FDs and memory are flat over 24 h, p99 is at or below the deadline, partner 429s drop toward zero, and connection reuse is high (fewer TLS handshakes).
- Agree rate limits and, if relevant, idempotency keys with the partner. Document a runbook for when the circuit breaker is open.

## Trade-offs
Fewer retries and failing fast mean some requests will fail rather than eventually succeed. This is the right trade, because immediate retries were causing the outage. A cache or fallback can soften the user impact.
