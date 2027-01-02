# FastAPI → partner API: socket leak, latency and 429 diagnosis

## 1. Diagnosis
Four defects reinforce each other:

| # | Defect | Effect |
|---|---|---|
| 1 | **`httpx.AsyncClient()` per request, never closed** | Each client owns its own connection pool, TLS context and sockets. Unclosed clients keep sockets (often in `ESTABLISHED`/`CLOSE_WAIT`) and buffers alive until GC, if ever. The results are steady memory growth, file descriptors reaching `ulimit -n`, and a **new TCP+TLS handshake on every call** (no keep-alive reuse). httpx emits `ResourceWarning`s for this, but they are hidden by default. |
| 2 | **`asyncio.wait_for(..., 2.0)` as the only deadline** | On timeout the inner task is cancelled, but the unclosed client and its half-used connection are left behind, which makes the leak worse. The outer 2 s also conflicts with httpx's own default (5 s), so you cannot tell connect, pool-wait and read timeouts apart. |
| 3 | **Up to 5 immediate retries, no backoff** | One slow partner call becomes up to **6 calls** within about 12 s (6 × 2 s). Under load this multiplies traffic exactly when the partner is struggling. That is a retry storm: the partner returns **429**, the 429s are probably retried as well, and load spikes again. Retrying non-idempotent calls can also duplicate side effects. |
| 4 | **No bound on outbound concurrency** | Each of the 4 workers opens as many connections as it has in-flight requests. Latency grows with queueing at the partner and in the kernel. **p99 ≈ 9 s** is consistent with several 2 s timeouts plus handshakes for each request. |

Raising the ulimit would only delay the failure. The root causes are resource lifecycle, the retry policy and the missing backpressure.

## 2. Code changes

### 2.1 One shared client per worker process (lifespan), with explicit limits and timeouts
```python
# partner_client.py
from contextlib import asynccontextmanager
import asyncio, random
import httpx
from fastapi import FastAPI, Request, HTTPException

LIMITS = httpx.Limits(max_connections=50, max_keepalive_connections=20, keepalive_expiry=30)
TIMEOUT = httpx.Timeout(connect=1.0, read=2.0, write=2.0, pool=0.5)  # pool: fail fast when saturated

@asynccontextmanager
async def lifespan(app: FastAPI):
    app.state.partner = httpx.AsyncClient(
        base_url=settings.partner_base_url, limits=LIMITS, timeout=TIMEOUT,
        headers={"User-Agent": "checkout-svc/1.0"},
    )
    yield
    await app.state.partner.aclose()          # closes pooled sockets on shutdown

app = FastAPI(lifespan=lifespan)
```
There is one client per worker (uvicorn runs the lifespan in each of the 4 processes), so the total connections to the partner are at most 4 × 50. Agree that ceiling with the partner.

### 2.2 Bounded retries: backoff, jitter, Retry-After and a total deadline
```python
RETRYABLE_STATUS = {429, 502, 503, 504}

class PartnerUnavailable(Exception): ...

async def call_partner(client: httpx.AsyncClient, path: str, *, idempotent: bool,
                       max_attempts: int = 3, deadline_s: float = 4.0) -> httpx.Response:
    loop = asyncio.get_running_loop()
    end = loop.time() + deadline_s
    for attempt in range(1, max_attempts + 1):
        try:
            async with asyncio.timeout(max(0.1, end - loop.time())):  # Python 3.11+
                resp = await client.get(path)
            if resp.status_code not in RETRYABLE_STATUS:
                return resp
            retry_after = _parse_retry_after(resp.headers.get("Retry-After"))
        except (httpx.ConnectError, httpx.ConnectTimeout, httpx.PoolTimeout):
            retry_after = None                      # request never reached partner: safe to retry
        except (httpx.ReadTimeout, TimeoutError):
            if not idempotent:
                raise PartnerUnavailable("timeout on non-idempotent call")
            retry_after = None
        if attempt == max_attempts:
            break
        backoff = retry_after or random.uniform(0, min(2.0, 0.2 * 2 ** attempt))  # full jitter
        if loop.time() + backoff >= end:
            break
        await asyncio.sleep(backoff)
    raise PartnerUnavailable("partner call failed within deadline")
```
- Send an **idempotency key** if the partner supports one, so write calls can be retried safely.
- `CancelledError` is not caught, so client disconnects and shutdown propagate correctly.
- Map `PartnerUnavailable` to a fast **503** (with `Retry-After`) or to a cached or degraded response. Do not let requests hang.

### 2.3 Backpressure and protection
- `max_connections` plus `pool=0.5` caps concurrency per worker. Optionally add an `asyncio.Semaphore` if you need a lower cap for one endpoint.
- Add a **circuit breaker**: after N consecutive failures or 429s, fail fast for 10–30 s, then half-open. This gives the partner room to recover.
- Consider a client-side **token-bucket rate limit** matching the partner's published quota, shared across workers (e.g. Redis) if the quota is global.
- Cache partner responses where the data semantics allow it.

### 2.4 Configuration
- Keep 4 uvicorn workers. Set `--timeout-graceful-shutdown` below the platform's termination grace period so `aclose()` runs.
- Set `ulimit -n` to a sensible fixed value (e.g. 65 536) as headroom, not as the fix.
- The ingress/proxy timeout must exceed the service's deadline (about 4 s plus margin), and the service deadline must stay below the caller's deadline.
- In CI and tests, enable `-W error::ResourceWarning` and `PYTHONASYNCIODEBUG=1` so leaks fail fast.

## 3. Verification

### Before deployment
1. **Reproduce the problem first.** Build a fake partner (e.g. a small ASGI stub) that injects latency, timeouts and 429s with `Retry-After`. Run a load test (k6 or locust) at production-like RPS against the **current** code, and record open FDs (`ls /proc/<pid>/fd | wc -l`), RSS, the p50/p95/p99 latencies and the partner call amplification (partner requests ÷ inbound requests).
2. **Unit tests** (pytest and `respx`, or `httpx.MockTransport`). Each should fail on the old code:
   - A timeout on an idempotent call retries at most `max_attempts`, with increasing delays. Patch `asyncio.sleep` to assert on them.
   - `Retry-After` is honoured, and the total deadline is never exceeded.
   - A 4xx other than 429 is not retried, and a non-idempotent read timeout is not retried.
   - A lifespan test with `with TestClient(app)` checks that one client is created and that it is closed on exit.
3. **Re-run the same load test on the fix.** Acceptance criteria:
   - FD count and RSS plateau over a 30–60 min soak.
   - Partner amplification ≤ 1.2 under normal conditions.
   - p99 within the target (e.g. < 2.5 s).
   - No `ResourceWarning`.
   - Under an injected partner outage, the service returns fast 503s and recovers when the partner does.

### After deployment
- Roll out by **canary** (one instance or 10%), comparing against the baseline for 1–2 h before continuing. Keep a tested rollback.
- Use dashboards and alerts for:
  - open FDs per process and RSS;
  - httpx pool wait time and `PoolTimeout` counts;
  - partner latency and status codes (especially 429);
  - retry count per request, and circuit-breaker state;
  - service p99 and 5xx rate.
- Confirm with the partner that their 429 rate has dropped, and agree a rate limit.
- Run a post-incident review. Track the config values (pool size, deadlines, retry counts) as owned settings, and revisit them as the load profile changes.

## 4. Residual risks
- Pool sizes and deadlines above are starting points. Tune them from measurements.
- If the partner's quota is global, per-worker limits are not enough, and you need a shared limiter.
- Retries of non-idempotent operations remain unsafe without partner idempotency support.
