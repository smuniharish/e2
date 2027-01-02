# FastAPI + httpx: memory growth, socket exhaustion, latency and 429s

## Diagnosis
The symptoms form a single feedback loop with four interacting causes.

1. **A new `httpx.AsyncClient()` per request, never closed.**
   - Each client owns a connection pool, an SSL context (expensive to build and memory-heavy) and open sockets. Without `aclose()` / `async with`, the sockets stay open until garbage collection, which is delayed and non-deterministic, and "Unclosed client" warnings appear.
   - Result: steady memory growth, file descriptors climbing until `ulimit -n` is hit (`OSError: [Errno 24] Too many open files`), and no keep-alive reuse. Every call does a new TCP and TLS handshake, which adds latency.
2. **`asyncio.wait_for(..., 2.0)` as the only timeout.**
   - Cancellation mid-request can leave connections in an indeterminate state. With a per-request client that is never closed, the cancelled sockets leak as well.
   - It bounds the whole call but distinguishes nothing (connect vs read vs pool wait). httpx's own default timeout of 5 s is not aligned with it.
3. **Immediate retries, up to 5, with no backoff or jitter.**
   - A timeout usually means the partner or the network is slow. Hammering it 5× immediately multiplies load by up to 6×, creating a retry storm. The partner then rate-limits you (**429**).
   - Worst-case latency per request is about 6 × 2 s = 12 s, which matches the observed **p99 ≈ 9 s**. Retrying 429s without honouring `Retry-After` makes it worse.
   - Retrying non-idempotent calls (POST) risks duplicate side effects.
4. **No concurrency limit across 4 workers.** Each uvicorn worker is a separate process with its own event loop. Unbounded concurrent outbound calls × 4 workers exceed both your socket budget and the partner's quota.

## Code changes

### One shared client per worker, created in lifespan
```python
from contextlib import asynccontextmanager
import httpx
from fastapi import FastAPI, Request

TIMEOUT = httpx.Timeout(connect=1.0, read=2.0, write=2.0, pool=0.5)
LIMITS = httpx.Limits(max_connections=50, max_keepalive_connections=20, keepalive_expiry=30)

@asynccontextmanager
async def lifespan(app: FastAPI):
    async with httpx.AsyncClient(
        base_url="https://partner.example.com",
        timeout=TIMEOUT,
        limits=LIMITS,
        http2=False,
    ) as client:
        app.state.partner = client
        yield

app = FastAPI(lifespan=lifespan)
```
Remove `asyncio.wait_for`. Use httpx's granular timeouts instead, plus an overall deadline per request if needed (`asyncio.timeout()` in 3.11+ around the whole retry loop, not each attempt).

### Bounded retries with exponential backoff, jitter and Retry-After
```python
import asyncio, random

RETRYABLE = {429, 502, 503, 504}

async def call_partner(client: httpx.AsyncClient, path: str, sem: asyncio.Semaphore):
    async with asyncio.timeout(4.0):  # total budget for the user request
        for attempt in range(3):       # 1 try + 2 retries
            try:
                async with sem:
                    r = await client.get(path)
                if r.status_code not in RETRYABLE:
                    r.raise_for_status()
                    return r.json()
                delay = _retry_after(r) or _backoff(attempt)
            except (httpx.ConnectTimeout, httpx.ReadTimeout, httpx.ConnectError):
                delay = _backoff(attempt)
            await asyncio.sleep(delay)
        raise PartnerUnavailable()

def _backoff(attempt: int) -> float:
    return random.uniform(0, min(2.0, 0.2 * 2 ** attempt))  # full jitter

def _retry_after(r: httpx.Response) -> float | None:
    v = r.headers.get("Retry-After")
    return float(v) if v and v.isdigit() else None
```
- Retry only idempotent operations, or use idempotency keys when the partner supports them.
- Add a **semaphore** (per worker) or token bucket sized to the partner quota ÷ number of workers. A shared quota across pods needs a distributed limiter, for example Redis.
- Add a **circuit breaker**: after N consecutive failures, fail fast for a cool-down, then half-open.
- Return a fast, clear error to the client (503 with `Retry-After`) or a cached or degraded response, instead of holding the request open.
- Alternatively use `tenacity` or a transport-level `httpx.AsyncHTTPTransport(retries=…)`. Note that the transport retries only connection errors.

## Configuration changes
- `ulimit -n` / container `nofile` raised to a sane value (for example 65,536) **as headroom only, not as the fix**.
- uvicorn: keep 4 workers, or size them to cores, and set `--limit-concurrency` and `--timeout-keep-alive` to shed load. Put the server behind a reverse proxy with timeouts aligned to the total request budget.
- Agree the rate limit with the partner and document the quota. Set max connections per worker to quota × latency ÷ workers.
- Log and metric labels: outbound status, attempt number and latency histogram.

## Verification

### Before deployment
- **Reproduce** in staging with a load test (Locust/k6) against a partner stub that injects latency, timeouts and 429s with `Retry-After`. Capture the baseline: RSS per worker, open FDs (`ls /proc/<pid>/fd | wc -l`, `lsof`), TCP states (`ss -tanp`, watching ESTABLISHED/TIME_WAIT/CLOSE_WAIT), p50/p95/p99 latency and the outbound request count per inbound request.
- Run with `PYTHONWARNINGS=default` / `-X dev` to surface `ResourceWarning: unclosed`. Use `tracemalloc` snapshots or `memray` to confirm that the allocations come from SSL contexts and clients.
- **Unit tests** using `httpx.MockTransport` / `respx`: the retry count is bounded, backoff is applied, `Retry-After` is honoured, POSTs are not retried without an idempotency key, and the circuit opens.
- **Soak test** for 1–2 h after the fix: memory and FDs should plateau, connection reuse should show (few new TLS handshakes), the amplification ratio should stay ≤ 1.x, and p99 should fall within the budget.

### During and after deployment
- Canary one pod or instance, compare its metrics with the baseline, then roll out progressively with a rollback ready.
- Dashboards and alerts: process RSS, open FDs as a % of the limit, the outbound 429 rate, retry rate, circuit state, p99 latency and error rate.
- Confirm with the partner that 429s drop. Watch for 24–72 h for slow leaks.

## Expected outcome
Memory and sockets stay flat. Latency becomes bounded by the 4 s budget (typical p99 around 1–2 s when the partner is healthy). Outbound traffic drops sharply, which removes the 429s, and failures degrade quickly instead of cascading.
