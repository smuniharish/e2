# Concurrency and profiling

Freshness: verified against the Go 1.25, 1.26 and 1.27 release notes and the Go GC guide; last reviewed 2026-12. Check the release notes of the toolchain in use before relying on version-specific behaviour.

## 1. Goroutine ownership patterns

Rule: whoever starts a goroutine must be able to stop it and must wait for it. Write the stop path before the work.

### Worker pool with bounded queue and shutdown
```go
func runWorkers(ctx context.Context, jobs <-chan Job, n int, handle func(context.Context, Job) error) error {
	g, ctx := errgroup.WithContext(ctx)
	for range n { // Go 1.22+ integer range
		g.Go(func() error {
			for {
				select {
				case <-ctx.Done():
					return ctx.Err()
				case j, ok := <-jobs:
					if !ok {
						return nil // producer closed the channel: clean exit
					}
					if err := handle(ctx, j); err != nil {
						return fmt.Errorf("job %s: %w", j.ID, err)
					}
				}
			}
		})
	}
	return g.Wait()
}
```
- The producer owns `jobs` and is the only goroutine that closes it.
- A buffered `jobs` channel gives backpressure: senders block when workers fall behind. Do not "fix" blocking by making the buffer unbounded.
- `errgroup.WithContext` cancels `ctx` on the first error, so other workers exit at their next `select`.

### Result collection without leaks
The leak shown in the Go 1.26 release notes is common: goroutines send to an unbuffered channel, the collector returns early on the first error, and the remaining senders block forever. Fixes, in order of preference:
1. Use `errgroup` and write results into a pre-sized slice by index (no channel).
2. Make the channel buffered to the number of senders: `ch := make(chan result, len(items))`.
3. Have senders `select` on `ctx.Done()` and cancel the context before returning early.

### Timers and tickers
- Always `defer ticker.Stop()`.
- Since Go 1.23 (for main modules whose `go` line is 1.23 or later), unstopped `time.Timer`/`time.Ticker` values are eligible for garbage collection and their channels are unbuffered; Go 1.27 removed the `asynctimerchan` GODEBUG that restored the old behaviour. Code that relied on a buffered timer channel (for example draining with `select { case <-t.C: default: }` before `Reset`) should be reviewed; with the new semantics `Reset` and `Stop` guarantee no stale value is received.

### Mutex discipline
```go
type Cache struct {
	mu    sync.Mutex
	items map[string]entry // guarded by mu
}

func (c *Cache) Get(k string) (entry, bool) {
	c.mu.Lock()
	defer c.mu.Unlock()
	e, ok := c.items[k]
	return e, ok
}
```
- Comment which fields each mutex guards; keep the mutex next to them.
- Never copy a struct containing a `sync.Mutex` after first use (`go vet` copylocks check).
- Do not call callbacks, perform I/O or send on channels while holding a lock.
- `sync.RWMutex` helps only when reads dominate and critical sections are long enough for reader parallelism to matter; measure with the mutex profile.

## 2. Context rules in practice
- `ctx` is the first parameter, named `ctx`; never pass `nil` (while migrating, pass `context.Background()` from the entry point and track threading the real context through).
- Every `WithCancel`, `WithTimeout`, `WithDeadline` returns a `cancel` that must be called (`defer cancel()`); `go vet` lostcancel flags omissions.
- Derive per-call deadlines from the inbound request deadline rather than fixed long timeouts.
- `context.WithCancelCause(parent)` plus `context.Cause(ctx)` (Go 1.20) records why work was cancelled; `context.WithoutCancel` (Go 1.21) detaches cleanup work (for example audit writes) from a cancelled request while keeping its values.
- Values in context are for request-scoped data crossing API boundaries (trace IDs, auth principal), with unexported key types; never for optional parameters.

## 3. Data races and the race detector
```text
go test -race -count=1 ./...
go test -race -run TestCheckout -count=200 ./internal/cart   # repeat a suspect test
go build -race -o app-race ./cmd/app                         # run a staging soak with the race build
```
- The detector reports only races that actually occur in the execution; increase coverage with concurrent tests and repeated runs.
- On Linux and Windows it needs cgo and a host C toolchain (macOS has not needed cgo since Go 1.20); set `CGO_ENABLED=1` for race jobs even if releases use `CGO_ENABLED=0`.
- Expect several times higher CPU and memory use; do not ship race builds to production traffic.

Reading a report: the first stack is the current access, the "Previous write/read" stack is the conflicting one, and "Goroutine N (running) created at" shows where each goroutine started. Fix by establishing a happens-before edge (mutex, channel operation, `sync.WaitGroup`, atomic) or by giving the data a single owner. A typical cause is a closure that writes a captured variable from several goroutines, or a slice `append` shared across goroutines.

`fatal error: concurrent map writes` / `concurrent map read and map write` is a runtime check that crashes even without `-race`; it is not recoverable.

## 4. Deterministic concurrency tests with testing/synctest
Available as GA since Go 1.25 (an experimental API existed in 1.24 behind `GOEXPERIMENT=synctest`).
```go
func TestRetryBackoff(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		calls := 0
		f := func() error { calls++; return errTransient }
		start := time.Now()
		go retry(context.Background(), f, 3, time.Second) // backoff 1s, 2s
		synctest.Wait()                                    // all goroutines in the bubble blocked
		time.Sleep(3 * time.Second)                        // virtual time: returns instantly
		synctest.Wait()
		if calls != 3 {
			t.Fatalf("calls = %d, want 3", calls)
		}
		if got := time.Since(start); got != 3*time.Second {
			t.Fatalf("elapsed %v", got)
		}
	})
}
```
Inside the bubble, `time` uses a fake clock that advances only when every goroutine in the bubble is durably blocked. Goroutines blocked on I/O outside the bubble (real network sockets) are not durably blocked; use in-memory fakes such as `net.Pipe`.

## 5. Goroutine leak diagnosis
1. Watch `runtime.NumGoroutine()` or the `/sched/goroutines:goroutines` runtime metric over time; steady growth under constant load indicates a leak.
2. Capture `/debug/pprof/goroutine?debug=1` twice, minutes apart; compare counts per stack. The stack whose count grows is the leak site.
3. On Go 1.27, fetch `/debug/pprof/goroutineleak` (or `pprof.Lookup("goroutineleak")`): it reports goroutines blocked on primitives unreachable from any runnable goroutine. It can miss leaks through primitives reachable from globals.
4. In tests, assert no goroutines outlive the test (a goleak-style check or the leak profile) for packages that start background work.

Typical root causes: missing `close` on a channel that a `range` loop waits on; sender after receiver exit; `time.After` in a long-lived `select` loop (allocates a timer per iteration; prefer a reused `time.Timer`); HTTP response bodies never closed, keeping transport goroutines alive.

## 6. Profiling procedures

### Enabling endpoints safely
```go
import _ "net/http/pprof" // registers on http.DefaultServeMux

go func() {
	// loopback-only admin listener; never expose publicly
	log.Println(http.ListenAndServe("127.0.0.1:6060", nil))
}()
```
Prefer a dedicated mux for the public server so pprof handlers are not reachable from it.

### CPU
```text
go tool pprof -http=127.0.0.1:8081 'http://127.0.0.1:6060/debug/pprof/profile?seconds=30'
```
Since Go 1.26 the web UI opens on the flame graph. Read `flat` (time in the function) vs `cum` (including callees). High `runtime.mallocgc`, `runtime.scanobject` or `runtime.gcBgMarkWorker` means allocation and GC cost; go to the allocs profile.

### Heap and allocations
```text
curl -s -o heap1.pb.gz http://127.0.0.1:6060/debug/pprof/heap
# ... wait under load ...
curl -s -o heap2.pb.gz http://127.0.0.1:6060/debug/pprof/heap
go tool pprof -sample_index=inuse_space -base heap1.pb.gz heap2.pb.gz   # growth = retention
go tool pprof -sample_index=alloc_space http://127.0.0.1:6060/debug/pprof/allocs  # churn
```
`inuse_*` answers "what is retained"; `alloc_*` answers "what creates GC work".

### Contention
```go
runtime.SetMutexProfileFraction(5)   // report on average 1 in 5 contention events
runtime.SetBlockProfileRate(10_000)  // sample on average one event per 10 microseconds spent blocked
```
Then read `/debug/pprof/mutex` and `/debug/pprof/block`. Enable only while investigating; both add overhead.

### Execution trace
```text
curl -s -o trace.out 'http://127.0.0.1:6060/debug/pprof/trace?seconds=5'
go tool trace trace.out
```
Use the trace for: goroutines runnable but not running (scheduler latency, `GOMAXPROCS` too low or CPU throttled), long GC STW or mark assist slices, syscalls blocking Ps. For rare events, keep a `trace.FlightRecorder` (Go 1.25+) running and call `WriteTo` when a latency SLO breach is detected.

### Benchmarks with profiles
```text
go test -run '^$' -bench BenchmarkEncode -benchmem -count=10 -cpuprofile cpu.out -memprofile mem.out ./codec > new.txt
benchstat old.txt new.txt
```

## 7. Worked diagnosis: OOM-killed service
Fixture: container limit 1 GiB, Go 1.24, `GOGC` default, no `GOMEMLIMIT`; `gctrace` shows live heap ~450 MiB before kills.
1. With `GOGC=100` the heap goal is about twice live heap plus roots, so ~900+ MiB heap plus stacks and runtime overhead exceeds 1 GiB during bursts.
2. Set `GOMEMLIMIT=900MiB` (leaving room for non-heap memory and cgo); verify with `gctrace` that cycles become more frequent as the limit nears and that GC CPU stays acceptable in the CPU profile.
3. Diff heap profiles to find what drives live heap to 450 MiB (often an unbounded cache or a buffer pool retaining large slices); bound it.
4. If live heap approaches the limit, the GC will consume up to its CPU cap and the process can still be killed: the fix is less retention or more memory, not tuning.
5. Record before/after: RSS peak, GC CPU fraction, p99 latency.

## 8. Worked diagnosis: CPU throttling
Fixture: Kubernetes CPU limit 2 on a 32-core node, Go 1.24, p99 spikes every few hundred ms.
1. Startup log shows `GOMAXPROCS=32`; container metrics show throttled periods.
2. 32 Ps burn the 2-CPU quota early in each CFS period, then all threads are throttled.
3. Fix: upgrade to Go 1.25+ (default follows the cgroup CPU limit) or set `GOMAXPROCS=2` explicitly; on 1.25+ remove any manual override unless measured, since setting it disables automatic updates.
4. Verify: throttling metric near zero and p99 restored under the same load.
