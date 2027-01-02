# FastAPI partner-call leak: diagnosis, fix and verification

## Diagnosis
The four symptoms (memory growth, socket exhaustion, high p99, partner 429s) come from one design with three defects that make each other worse.

1. **An `httpx.AsyncClient` created per request and never closed.** Each client has its own connection pool, TLS context and buffers. An unclosed client keeps its sockets (often in keep-alive or `CLOSE_WAIT`) until garbage collection eventually runs, which may be much later. Under load this produces:
   - steadily growing RSS (client objects, SSL contexts, response buffers);
   - file descriptors climbing to the `ulimit`, after which new connects fail with `OSError: Too many open files`;
   - no connection reuse, so every call pays a TCP and TLS handshake, which raises latency and load on the partner.
2. **`asyncio.wait_for(..., 2.0)` as the only timeout.** On timeout the inner task is cancelled. The cancelled request's connection may be dropped mid-stream rather than returned cleanly, and with a per-request client nothing ever closes the pool. httpx's own timeouts (connect, read, write and **pool acquisition**) are not tuned, so you cannot see *which* phase is slow.
3. **Up to 5 immediate retries.** One slow partner response becomes up to **6 attempts** with no backoff, all while the partner is already slow. That is a retry storm. Load on the partner multiplies about 6x, it protects itself with 429, the 429s (or timeouts) trigger more retries, and per-request latency approaches 6 × 2 s = 12 s. That matches a p99 of 9 s. Across **4 uvicorn workers** (four separate processes, each with its own event loop) nothing caps total concurrency towards the partner.

**Feedback loop:** partner slows → timeouts → immediate retries → more sockets and clients → fd and memory exhaustion plus 429 → more failures and retries.

Check before changing anything, so the after-state can be compared:
- `ls /proc/<pid>/fd | wc -l` and `ss -tanp | grep <partner-ip> | awk '{print $1}' | sort | uniq -c` (look for ESTABLISHED and CLOSE_WAIT growth);
- `tracemalloc` snapshots or `py-spy dump` on one worker; look for `ResourceWarning: Unclosed client` when running with `-W default`;
- metrics for partner attempts per inbound request, and response-code mix.

## Code changes
One client per worker process, created and closed in the lifespan, with explicit timeouts and pool limits:

```python
from contextlib import asynccontextmanager
import asyncio, random
import httpx
from fastapi import FastAPI, Request, HTTPException

TIMEOUT = httpx.Timeout(connect=0.5, read=1.5, write=1.0, pool=0.5)
LIMITS = httpx.Limits(max_connections=50, max_keepalive_connections=20, keepalive_expiry=30)

@asynccontextmanager
async def lifespan(app: FastAPI):
    app.state.partner = httpx.AsyncClient(base_url=settings.partner_url, timeout=TIMEOUT, limits=LIMITS)
    app.state.partner_sem = asyncio.Semaphore(settings.partner_concurrency)  # per worker
    yield
    await app.state.partner.aclose()

app = FastAPI(lifespan=lifespan)

RETRYABLE = {429, 502, 503, 504}

async def call_partner(request: Request, path: str) -> httpx.Response:
    client: httpx.AsyncClient = request.app.state.partner
    sem: asyncio.Semaphore = request.app.state.partner_sem
    async with asyncio.timeout(3.0):          # total budget for the operation, incl. retries
        for attempt in range(3):              # 1 try + 2 retries (idempotent GET only)
            async with sem:
                try:
                    resp = await client.get(path)
                except (httpx.ConnectTimeout, httpx.ReadTimeout, httpx.ConnectError):
                    resp = None
            if resp is not None and resp.status_code not in RETRYABLE:
                return resp
            if attempt == 2:
                break
            delay = min(1.0, 0.1 * 2 ** attempt) * random.uniform(0.5, 1.0)  # capped exp. backoff + jitter
            if resp is not None and (ra := resp.headers.get("Retry-After")):
                if ra.isdigit():  # Retry-After may be an HTTP date; ignore that form here
                    delay = max(delay, float(ra))
            await asyncio.sleep(delay)
    raise HTTPException(status_code=503, detail="partner unavailable")
```

Notes:
- The outer `asyncio.timeout` (3.11+) cancels cleanly. Do not catch `CancelledError` without re-raising it. An over-budget `Retry-After` causes a fast 503, not a long wait.
- **Retry only idempotent requests.** For POSTs, send an idempotency key or do not retry.
- Add a **circuit breaker** (for example, open after N consecutive failures for 10-30 s) so a struggling partner is not pinged at all while it is down. Return a fast 503 or a cached or degraded response.
- Optionally, a **retry budget** (retries ≤ 10-20% of requests per window) caps amplification even if per-call rules are wrong.
- For load-test comparison, put the partner URL, timeouts, limits and concurrency in validated settings, not literals.

## Configuration changes
- **Total partner concurrency = workers × semaphore.** Agree a cap with the partner (their rate limit) and divide it among the 4 workers and any replicas. If there are many pods, a shared limiter or egress proxy may be needed.
- uvicorn: keep 4 workers (one per core). Set `--timeout-keep-alive` and graceful shutdown below the platform's termination grace.
- Raise `ulimit -n` only as headroom (for example 65 536). It is not the fix, and it must not hide a leak.
- Alert on open fds per worker, RSS slope, partner attempts per request, 429 rate, breaker state and pool-wait timeouts.

## Verification
**Before deployment**
- Unit tests with `httpx.MockTransport` (or respx):
  - the same client instance serves many calls;
  - a 503/429 sequence produces at most 3 attempts, with sleeps between them, and `Retry-After` is honoured;
  - a slow handler hits the 3 s budget and returns 503;
  - POSTs are never retried.
  - Each test should fail on the old code.
- Lifespan test: `with TestClient(app)` confirms the client closes on shutdown, with no `ResourceWarning` under `-W error::ResourceWarning`.
- Load test against a stub partner that injects latency, 429s and outages. At the same RPS as production, run **old and new** for 30-60 min and compare:
  - fd count (flat after warm-up);
  - RSS (flat);
  - p50/p99 latency (p99 ≤ 3 s by construction);
  - partner attempts per request (≤ 1.2 normally).
  - Use `PYTHONASYNCIODEBUG=1` in one run to catch blocking calls.

**After deployment**
- Canary one instance, or a small percentage. Watch the same metrics against baseline, plus the partner's 429 rate. Roll back if fds or RSS keep climbing or error budgets burn.
- Check with the partner that 429s have fallen. Keep the dashboards and alerts as regression guards.

**Residual risk:** if the partner's capacity is simply below peak demand, these changes make failure fast and bounded rather than invisible. Caching, queueing or a raised quota then becomes a product and contract decision.
