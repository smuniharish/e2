# Concurrency, performance, data and security

Freshness: verify against current CPython, pandas, NumPy and server documentation; last reviewed 2026-12. Version notes are given where behaviour changed recently.

## 1. Threads and processes

```python
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor, as_completed

import httpx


def fetch_status(client: httpx.Client, url: str) -> int:
    return client.get(url, timeout=5.0).status_code


def check_urls(urls: list[str]) -> dict[str, int]:
    results: dict[str, int] = {}
    with httpx.Client() as client, ThreadPoolExecutor(max_workers=16) as pool:
        futures = {pool.submit(fetch_status, client, u): u for u in urls}
        for fut in as_completed(futures):
            results[futures[fut]] = fut.result()   # re-raises the worker's exception
    return results


def checksum(path: str) -> str:
    import hashlib
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


if __name__ == "__main__":      # required for process pools on spawn-based platforms
    with ProcessPoolExecutor() as pool:
        digests = list(pool.map(checksum, ["a.bin", "b.bin"], chunksize=1))
```

Notes:
- Worker functions for process pools must be importable top-level functions; arguments and results are pickled.
- The default start method differs by platform: spawn on Windows and macOS; on other POSIX platforms such as Linux, forkserver from 3.14 (fork before). Code must not rely on inherited global state; request fork explicitly via `get_context("fork")` only when it is known to be safe.
- Shared mutable state between threads needs `threading.Lock`; prefer passing data through `queue.Queue`.
- Hashing large buffers (hashlib) and many NumPy operations release the GIL, so threads can help there.

## 2. asyncio

```python
import asyncio

import httpx


async def fetch(client: httpx.AsyncClient, sem: asyncio.Semaphore, url: str) -> bytes:
    async with sem:                                   # bound concurrency
        async with asyncio.timeout(5):                # 3.11+; use asyncio.wait_for on older versions
            resp = await client.get(url)
            resp.raise_for_status()
            return resp.content


async def fetch_all(urls: list[str]) -> list[bytes]:
    sem = asyncio.Semaphore(20)
    async with httpx.AsyncClient() as client:
        async with asyncio.TaskGroup() as tg:         # 3.11+
            tasks = [tg.create_task(fetch(client, sem, u)) for u in urls]
    return [t.result() for t in tasks]


if __name__ == "__main__":
    asyncio.run(fetch_all(["https://example.com"]))
```

| Concern | Practice |
|---|---|
| Structured concurrency | `TaskGroup` cancels siblings when one task fails and raises an `ExceptionGroup` (handle with `except*`) |
| Partial results wanted | `asyncio.gather(*aws, return_exceptions=True)` and inspect each result |
| Blocking call | `await asyncio.to_thread(blocking_fn, arg)`; CPU-bound work to a process pool via `loop.run_in_executor` |
| Fire-and-forget | Keep a reference (set of tasks with a done callback that discards them) or the task may be garbage-collected; better, use a TaskGroup owned by the service lifetime |
| Cancellation | Clean up in `try/finally`; if you catch `CancelledError`, re-raise it |
| Timeouts | `asyncio.timeout()` / `wait_for`; on timeout the inner task is cancelled |
| Shutdown | Handle SIGTERM (`loop.add_signal_handler` on Unix), stop accepting work, cancel or drain tasks with a deadline |
| Debugging | `PYTHONASYNCIODEBUG=1` or `asyncio.run(main(), debug=True)` reports slow callbacks and never-awaited coroutines |

Common blocking calls that do not belong on the loop: `requests`, `time.sleep`, synchronous DB drivers, large file reads, `subprocess.run`, CPU-heavy parsing or compression.

## 3. Profiling and performance

1. Reproduce with representative data and record a baseline (wall time, peak memory).
2. Profile:
   - `python -m cProfile -o profile.out app.py` then `python -m pstats profile.out` (`sort cumtime`, `stats 20`), or a viewer such as snakeviz.
   - Sampling profiler (for example py-spy `top`/`record`) for production-like processes with low overhead.
   - `tracemalloc` snapshots for memory growth; `timeit` for micro-comparisons.
3. Fix the algorithm first, then data structures, then vectorise, then consider compiled extensions.

Typical wins:
| Slow pattern | Faster pattern |
|---|---|
| `if x in big_list` inside a loop (O(n*m)) | Build a `set` once |
| `s += piece` in a loop | Collect pieces in a list, `"".join(pieces)` |
| Python loop over NumPy array elements | Vectorised array expressions, `np.where`, broadcasting |
| `df.iterrows()` / `apply(axis=1)` | Column-wise vectorised operations, `np.select`, `merge` |
| `pd.concat` inside a loop | Accumulate frames in a list, concat once |
| Repeated identical computation | `functools.lru_cache` / `cache` on pure functions with hashable args |
| Loading whole file to process lines | Iterate the file object line by line |

```python
import numpy as np

prices = np.asarray(prices_list, dtype=np.float64)
qty = np.asarray(qty_list, dtype=np.int64)
revenue = (prices * qty).sum()                          # instead of a Python loop
discounted = np.where(qty > 100, prices * 0.9, prices)  # vectorised conditional
```

## 4. pandas pitfalls

```python
import pandas as pd

df = pd.read_csv(
    "orders.csv",
    usecols=["order_id", "country", "status", "amount", "created_at"],
    dtype={"order_id": "int64", "country": "category", "status": "category", "amount": "float64"},
    parse_dates=["created_at"],
)
print(df.memory_usage(deep=True).sum() / 1e6, "MB")

# Wrong: chained indexing assignment may modify a temporary copy.
# df[df["status"] == "open"]["amount"] = 0

# Right: one indexing operation.
df.loc[df["status"] == "open", "amount"] = 0

# Explicit copy when deriving a frame you will mutate.
open_orders = df[df["status"] == "open"].copy()
```

| Pitfall | Guidance |
|---|---|
| Chained assignment | Use a single `.loc[mask, col] = value`; with Copy-on-Write (default in pandas 3.0; verify your version) chained assignment never updates the original |
| object dtype strings | Use `category` for low-cardinality columns; consider the string dtype for text |
| Integers with missing values | NumPy int columns become float when NaN appears; use nullable `Int64` if exactness matters |
| Money in float | Store integer minor units or `Decimal` outside pandas; round deliberately |
| Time zones | Parse to timezone-aware UTC (`pd.to_datetime(..., utc=True)`), convert for display only |
| Silent join explosions | `merge(..., validate="one_to_one")` or `"many_to_one"` to assert key cardinality |
| Large files | `chunksize=` iteration, `usecols`, or columnar formats (Parquet) with column pruning |
| Index alignment surprises | Arithmetic aligns on index labels; reset or align indexes explicitly |

## 5. Deployment and runtime

- WSGI apps (for example Flask, Django sync) run under a WSGI server such as gunicorn (`gunicorn -w 4 -b 0.0.0.0:8000 myapp.wsgi:application`); ASGI apps (for example FastAPI, Starlette, Django async) run under an ASGI server such as uvicorn or hypercorn. Never use framework development servers in production.
- Worker count: start from CPU cores for CPU-bound sync apps and tune by measurement; async workers handle many connections each, so fewer processes are needed.
- Set server timeouts and graceful-shutdown timeouts below the platform's termination grace period.
- Containers: run as a non-root user, set `PYTHONDONTWRITEBYTECODE=1` and `PYTHONUNBUFFERED=1` (unbuffered stdout logs), install from the lockfile, and use a slim base image matching the tested Python version.
- Initialise expensive clients (DB pools, HTTP clients) once per process at startup, not per request; with pre-fork servers, create them after the fork (per worker).

## 6. Security

| Risk | Unsafe | Safe |
|---|---|---|
| Command injection | `subprocess.run(f"convert {name} out.png", shell=True)`, `os.system(...)` | `subprocess.run(["convert", "--", name, "out.png"], check=True, timeout=60)`; prefer a library API over a subprocess |
| Code-executing deserialization | `pickle.loads(data)`, `marshal`, `shelve`, `jsonpickle.decode` on untrusted data | JSON or another data-only format with schema validation |
| YAML | `yaml.load(text, Loader=yaml.Loader)`, `yaml.unsafe_load` | `yaml.safe_load(text)` |
| Code evaluation | `eval`, `exec` on input | `ast.literal_eval` for Python literals, or a real parser |
| SQL injection | `cursor.execute(f"... WHERE id = {user_id}")` | `cursor.execute("... WHERE id = %s", (user_id,))` (placeholder style depends on the driver) |
| Path traversal | `open(base / user_path)` | Resolve and verify: `p = (base / user_path).resolve(); p.is_relative_to(base.resolve())` (3.9+) |
| Archive extraction | `tar.extractall(dest)` on untrusted archives | `tar.extractall(dest, filter="data")` where available (3.12+ and security backports), plus size and member-count limits; validate zip member names |
| XML | Parsers with entity expansion on untrusted input | A hardened parser such as defusedxml |
| Temporary files | `open("/tmp/fixed-name")` | `tempfile.NamedTemporaryFile` / `TemporaryDirectory` |
| Tokens | `random.choice` | `secrets.token_urlsafe(32)` |
| Secret comparison | `a == b` | `hmac.compare_digest(a, b)` |
| TLS | `verify=False` | Default verification; configure a CA bundle if needed |

If a legacy system must keep pickle for trusted data, restrict loadable classes with an `Unpickler` subclass overriding `find_class` to an explicit allow-list, authenticate the payload (HMAC) before loading, and plan migration to a data-only format; this reduces but does not remove the risk.
