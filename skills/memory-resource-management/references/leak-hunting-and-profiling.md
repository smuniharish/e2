# Leak hunting and profiling

Freshness: verify tool names, flags and output formats against current runtime documentation; last reviewed 2026-12.

## 1. Leak investigation procedure

1. **Confirm growth is real.** Plot RSS and managed heap-after-GC (not heap-before-GC) over at least several load cycles. A sawtooth that returns to a flat baseline is normal GC behaviour. A rising floor is retention.
2. **Separate heap from native.** If managed heap-after-GC is flat but RSS rises, suspect native allocations (compression libraries, TLS, image codecs, direct buffers, thread stacks, memory-mapped files) or allocator retention.
3. **Correlate with traffic.** Does growth track request count, a specific endpoint, tenant, deploy, cron job or configuration reload? Reloads that re-register listeners are a common cause.
4. **Capture comparable snapshots.** Take a snapshot after warm-up, apply a known amount of load, force or wait for GC, take a second snapshot. Diff by type and allocation site.
5. **Follow retention paths.** For the top growing types, inspect the path to GC roots (static fields, thread locals, caches, emitters, schedulers, class loaders). The first object on the path that you did not expect to live long is usually the bug.
6. **Reproduce in a test.** Write a test that performs the operation N times and asserts retained count or size does not grow with N (for example via weak references that must become clear, or object counts).
7. **Fix and re-soak.** Confirm the floor flattens over a full soak run.

Count resources other than memory the same way: FDs, threads, goroutines, timers, database sessions. A steadily increasing count under constant load is a leak.

## 2. Tools by ecosystem

| Ecosystem | Heap / allocation tools | Other resource views |
|---|---|---|
| JVM | `jcmd <pid> GC.heap_dump <file>`, `jcmd <pid> GC.class_histogram`, Java Flight Recorder (`jcmd <pid> JFR.start`), heap analysers such as Eclipse MAT | `jcmd <pid> Thread.print`, Native Memory Tracking (`-XX:NativeMemoryTracking=summary` then `jcmd <pid> VM.native_memory summary`) |
| .NET | `dotnet-counters monitor`, `dotnet-gcdump collect`, `dotnet-dump collect` then `analyze` | `dotnet-counters` for thread pool and GC metrics |
| Go | `net/http/pprof` endpoints: `/debug/pprof/heap`, `/debug/pprof/allocs`; `go tool pprof -base old.pb.gz new.pb.gz` to diff | `/debug/pprof/goroutine?debug=2` for goroutine leaks; `runtime.NumGoroutine()` metric |
| Python | `tracemalloc` (`take_snapshot()`, `compare_to(old, "lineno")`), `gc.get_objects()` counts, sampling profilers such as memray or py-spy (verify availability) | `/proc/<pid>/fd`, `threading.enumerate()`, `asyncio.all_tasks()` |
| Node.js | `--inspect` with Chrome DevTools heap snapshots, `v8.writeHeapSnapshot()`, `--heapsnapshot-near-heap-limit` | `process.getActiveResourcesInfo()` (verify Node version) |
| C / C++ | AddressSanitizer and LeakSanitizer (`-fsanitize=address`), Valgrind memcheck/massif, heaptrack, allocator profilers (jemalloc/tcmalloc heap profiling) | `/proc/<pid>/fd`, `/proc/<pid>/smaps_rollup` |
| Rust | Same native tools as C/C++, plus allocator-level profilers (dhat-style instrumentation) | Same as C/C++; check for `Rc` cycles and `mem::forget` |
| Linux, any process | `/proc/<pid>/status` (VmRSS, Threads), `/proc/<pid>/smaps_rollup`, `pmap -x <pid>` | `ss -tanp` for sockets and states, `lsof -p <pid>` |

Python diff example:
```python
import tracemalloc
tracemalloc.start(25)                 # keep 25 frames per allocation
before = tracemalloc.take_snapshot()
run_workload(iterations=10_000)
after = tracemalloc.take_snapshot()
for stat in after.compare_to(before, "traceback")[:10]:
    print(stat)
    for line in stat.traceback.format():
        print(line)
```

Go diff example:
```bash
curl -s http://localhost:6060/debug/pprof/heap > heap1.pb.gz
# apply load
curl -s http://localhost:6060/debug/pprof/heap > heap2.pb.gz
go tool pprof -sample_index=inuse_space -base heap1.pb.gz app heap2.pb.gz
```
Expose pprof endpoints only on an internal, authenticated interface.

## 3. Common retention roots to check first

- Static or global maps, registries and singletons.
- Caches without size bounds or with TTL but no maximum size.
- Event emitters, observers and message-bus subscriptions created per request or per reload.
- Thread locals in pooled threads (values outlive the request).
- Closures captured by timers, scheduled jobs or retry loops.
- Class loaders retained after redeploy in application servers.
- Goroutines or async tasks blocked on channels or futures nobody will complete.
- Request contexts stored into long-lived structures (logging, metrics labels with unbounded values).
- Metrics with high-cardinality labels (user IDs, URLs) growing the in-process registry.

## 4. Handling dumps safely

Heap dumps and core files contain request bodies, tokens and personal data. Capture only with authorization, store encrypted in a restricted location, share redacted findings rather than raw dumps, and delete after analysis. Prefer allocation-site profiles (which contain stack traces, not data) when they are sufficient.

## 5. Writing a leak regression test

```java
@Test
void listenerIsReleasedAfterClose() {
    var bus = new EventBus();
    var component = new Component(bus);
    var ref = new java.lang.ref.WeakReference<>(component);
    component.close();               // must unsubscribe from bus
    component = null;
    for (int i = 0; i < 10 && ref.get() != null; i++) {
        System.gc();                 // a hint only; loop and bound the attempts
    }
    assertNull(ref.get(), "component still reachable after close");
}
```
GC-dependent tests can be flaky; keep them few, targeted and bounded, and prefer counting registered listeners directly when the API allows.
