# Concurrency primitives and patterns

Freshness: verify primitive names and signatures against current language and runtime documentation; last reviewed 2026-12.

## 1. Primitive map by ecosystem

| Need | Java | Go | Rust | Python | C++ | JavaScript/TypeScript |
|---|---|---|---|---|---|---|
| Mutual exclusion | `synchronized`, `ReentrantLock` | `sync.Mutex` | `std::sync::Mutex` | `threading.Lock`, `asyncio.Lock` | `std::mutex` + `std::scoped_lock` | Not needed for single-threaded loop; use `Atomics` with `SharedArrayBuffer` across workers |
| Readers-writer | `ReentrantReadWriteLock`, `StampedLock` | `sync.RWMutex` | `std::sync::RwLock` | none in stdlib | `std::shared_mutex` | n/a |
| Atomic value | `AtomicInteger`, `AtomicReference`, `VarHandle` | `sync/atomic` (`atomic.Int64`, `atomic.Pointer[T]`) | `std::sync::atomic::*` | none for user code; rely on locks | `std::atomic<T>` | `Atomics.*` on typed arrays |
| One-time init | holder-class idiom, `volatile` + DCL | `sync.Once`, `sync.OnceValue` | `std::sync::OnceLock`, `LazyLock` | module import, `functools.cache` under lock | `std::call_once`, function-local static | module scope |
| Bounded queue | `ArrayBlockingQueue` | buffered channel `make(chan T, n)` | `std::sync::mpsc::sync_channel(n)`, async runtime channels | `queue.Queue(maxsize=n)`, `asyncio.Queue(maxsize=n)` | custom or library | library or stream with highWaterMark |
| Permits | `Semaphore` | buffered channel or `golang.org/x/sync/semaphore` | runtime semaphore (e.g. `tokio::sync::Semaphore`) | `threading.Semaphore`, `asyncio.Semaphore` | `std::counting_semaphore` (C++20) | library (p-limit style) |
| Wait for condition | `Condition`, `CountDownLatch` | `sync.Cond` (rarely), channels, `sync.WaitGroup` | `Condvar`, `Barrier` | `threading.Condition`, `Event` | `std::condition_variable` | Promises |
| Cancellation | `Future.cancel`, interrupts, structured task scopes (`StructuredTaskScope`, a preview API across recent JDK releases; check your JDK's release notes before relying on it) | `context.Context` | dropping futures, `CancellationToken` in runtimes | `Task.cancel()`, `asyncio.TaskGroup` | `std::stop_token` (C++20) | `AbortController` / `AbortSignal` |

Rules that apply everywhere:
- Re-entrancy: Java intrinsic locks and `ReentrantLock` are re-entrant; Go, Rust and `threading.Lock` are not. Re-locking a non-re-entrant lock on the same thread deadlocks.
- Lock poisoning: Rust `Mutex::lock` returns `Err` if a holder panicked; decide explicitly whether the invariant can be trusted before calling `into_inner` on the poison error.
- Never hold a synchronous mutex across an `await`. In async Rust use the runtime's async mutex only when the lock genuinely must span an await; otherwise restructure.

## 2. Safe publication and memory ordering

Pattern: one thread prepares data, then signals readiness.

```cpp
std::atomic<bool> ready{false};
Payload data;                         // plain memory

// producer
data = build();
ready.store(true, std::memory_order_release);   // earlier writes cannot sink below

// consumer
while (!ready.load(std::memory_order_acquire)) { /* wait or yield */ }
use(data);                                      // guaranteed to see build() result
```

Using `memory_order_relaxed` on either side breaks the guarantee: the consumer may see `ready == true` and stale `data`. Sequentially consistent ordering (the default) is always at least as strong; relax only with measurement and review.

Java equivalent: declare the flag `volatile`, or publish through a `final` field, a concurrent collection or an `AtomicReference`. Go: use a channel close, `sync.Once`, or `atomic.Pointer[T]`; Go atomics are sequentially consistent.

Compare-and-set loop for lock-free update of a single value:
```java
AtomicLong max = new AtomicLong(Long.MIN_VALUE);
void observe(long v) {
    long cur;
    do { cur = max.get(); if (v <= cur) return; }
    while (!max.compareAndSet(cur, v));
}
```
Beware ABA when the value is a pointer that can be freed and reused; use versioned references or a garbage-collected environment.

## 3. Async runtime hazards

| Hazard | Symptom | Fix |
|---|---|---|
| Blocking call on the loop (sync HTTP client, `time.sleep`, file I/O, heavy JSON parse) | All requests on that loop stall; p99 spikes in lockstep | Use async client; offload with `asyncio.to_thread`, `run_in_executor`, `spawn_blocking`, worker threads |
| Fire-and-forget task | Exceptions lost; task outlives request; memory grows | Keep a reference; use `TaskGroup` / scoped spawning; log task failures |
| Unawaited promise or coroutine | Work silently never runs, or runs after response | Lint for floating promises; `await` or explicitly attach a handler |
| Sync-over-async (blocking wait on an async result) | Deadlock when the loop or a single-threaded context must resume the awaited work | Make the call chain async end to end |
| Unbounded `gather` / `Promise.all` over user-sized input | Thousands of concurrent downstream calls | Bounded concurrency with a semaphore or worker pool |
| Cancellation swallowed | Shutdown hangs; timeouts do not stop work | Re-raise cancellation exceptions; check tokens in long loops |

Python note: the GIL serializes bytecode in the default CPython build, so CPU-bound threads do not run in parallel there, but data races between bytecodes still occur (for example `x += 1` is not atomic). Free-threaded builds change performance characteristics; verify against the installed interpreter.

## 4. Sizing pools and queues: worked example

Service handles 400 requests/s. Each request makes one database call taking 20 ms on average and spends 5 ms on CPU.

- In-flight database calls (Little's law): 400 x 0.020 = 8. Allow headroom for p99 latency of 80 ms: 400 x 0.080 = 32. A connection pool of about 32 to 40 covers bursts; check that the database's total connection limit divided across all instances still allows it.
- CPU: 400 x 0.005 = 2 cores busy. A CPU pool of 4 workers on a 4-core instance is ample.
- Queue in front of the pool: decide the maximum acceptable queueing delay (say 200 ms). Capacity = arrival rate x max delay = 400 x 0.2 = 80 items. Beyond that, reject with a retryable error rather than letting latency grow without bound.
- Re-derive after any latency change in the dependency: doubling database latency doubles needed in-flight capacity.

## 5. Backpressure options

| Mechanism | Where | Notes |
|---|---|---|
| Bounded blocking queue | In-process pipelines | Producer blocks; ensure the producer is not the event loop |
| Semaphore around calls | Fan-out to a dependency | Acquire with timeout; release in finally |
| Reactive/stream demand (request-n) | Streaming frameworks | Consumer pulls; producer never exceeds demand |
| Load shedding at ingress | Servers | Reject with 429/503 plus Retry-After when queue wait exceeds budget |
| Credit-based flow control | Protocols (HTTP/2 windows, gRPC streams) | Respect the transport's flow control; do not buffer around it |

## 6. Cancellation and shutdown sequence

1. Stop accepting new work (close listener, mark not-ready so load balancers drain).
2. Signal cancellation to long-running tasks via the token or context.
3. Wait for in-flight work up to a drain deadline (shorter than the orchestrator's termination grace period).
4. Cancel remaining tasks; wait briefly for them to observe cancellation.
5. Flush buffers and close pools, files and connections in reverse order of acquisition.
6. Exit with a status that distinguishes clean from forced shutdown.

Go sketch:
```go
ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
defer cancel()
if err := server.Shutdown(ctx); err != nil { // stops intake, waits for handlers
    log.Printf("forced shutdown: %v", err)
}
workerCancel()   // cancel background workers' context
wg.Wait()        // join workers (they must honour ctx.Done())
db.Close()
```

## 7. Choosing per-key ordering strategies
- Single consumer per partition (hash key to worker): preserves per-key order, parallel across keys; watch for hot keys.
- Striped locks (array of N mutexes indexed by hash): cheaper than per-key locks; collisions serialize unrelated keys, so choose N well above worker count.
- Optimistic concurrency (version column, compare-and-set): no lock held; conflicts surface as retries; good when conflicts are rare.

## 8. Implementation patterns

Check-then-act fixed with a single atomic operation (Go):
```go
// Racy: two goroutines can both see "absent" and both insert.
// Fixed: LoadOrStore performs check and insert atomically.
actual, loaded := cache.LoadOrStore(key, newValue) // cache is a sync.Map
if loaded {
    newValue = actual.(*Entry)
}
```

Condition variable with predicate loop and timeout (Python):
```python
import threading

class BoundedBuffer:
    def __init__(self, capacity: int):
        self._items, self._cap = [], capacity
        self._cv = threading.Condition()

    def put(self, item, timeout: float) -> bool:
        with self._cv:
            if not self._cv.wait_for(lambda: len(self._items) < self._cap, timeout):
                return False  # caller decides: retry, shed, or surface backpressure
            self._items.append(item)
            self._cv.notify_all()
            return True
```

Offloading blocking work from an event loop and bounding concurrency (Python asyncio):
```python
import asyncio

sem = asyncio.Semaphore(32)  # cap in-flight downstream calls

async def handle(req):
    async with sem:
        async with asyncio.timeout(2.0):          # Python 3.11+
            data = await fetch_async(req)
    return await asyncio.to_thread(cpu_heavy_transform, data)  # keep loop responsive
```

Lock ordering by stable ID to prevent deadlock (Rust):
```rust
fn transfer(a: &Account, b: &Account, amount: u64) -> Result<(), TransferError> {
    if a.id == b.id { return Err(TransferError::SameAccount); } // same mutex twice would deadlock
    let (first, second) = if a.id < b.id { (a, b) } else { (b, a) };
    let mut g1 = first.state.lock().unwrap();
    let mut g2 = second.state.lock().unwrap();
    // debit/credit g1 and g2 according to which one is `a`
    Ok(())
}
```

Bounded worker pool with explicit rejection (Java):
```java
var pool = new ThreadPoolExecutor(
    8, 8, 0L, TimeUnit.MILLISECONDS,
    new ArrayBlockingQueue<>(1000),                 // bounded queue
    new ThreadPoolExecutor.AbortPolicy());          // throws RejectedExecutionException
```
