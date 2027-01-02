# Fixing the crash, the goroutine leak and the unbounded fan-out in the aggregation service

## Diagnosis

The three symptoms have one root cause: the per-SKU goroutines have no owner, no limit and no stop path.

1. **`fatal error: concurrent map writes`.** The per-SKU goroutines write results into a shared `map[string]Price` (or mutate a shared struct containing a map) without synchronisation. This is a runtime check, not a panic. `recover` can't catch it, so the whole process dies. It shows up only intermittently because two writes have to overlap.
2. **Unbounded goroutine growth.** There are several contributing causes:
   - `http.DefaultClient` has **no timeout**. When the pricing API stalls, every per-SKU goroutine blocks forever in `Do`. Each request adds up to 5,000 more.
   - On non-200 responses `resp.Body` is never closed. The connection can't go back to the pool, and its transport read/write goroutines and file descriptor stay alive. This also eventually causes "too many open files" and new dials for every call.
   - The collector probably returns on the first error while other goroutines are still blocked sending to an unbuffered results channel. Those senders leak.
   - There is no context propagation, so a client that disconnects doesn't cancel anything.
3. **Fan-out of up to 5,000 goroutines per request.** Each request is bounded, but the total isn't: at 100 concurrent requests that's 500,000 goroutines and as many outbound connections. You hammer the pricing API, exhaust ephemeral ports and file descriptors, and stack memory grows.

Confirm these before changing code. Run `go test -race ./...` to get the exact conflicting stacks for the map write. Capture `/debug/pprof/goroutine?debug=1` twice under load, a few minutes apart, on a loopback-only admin port. The stacks whose counts grow should be `net/http.(*persistConn).readLoop`/`writeLoop` (unclosed bodies) and `chan send` or `(*Client).do` in the SKU worker.

## Fix 1: a dedicated, bounded HTTP client

```go
func newPricingClient() *http.Client {
	t := http.DefaultTransport.(*http.Transport).Clone()
	t.MaxIdleConnsPerHost = 64        // default 2 forces constant redials under fan-out
	t.MaxConnsPerHost = 64            // hard cap on sockets to the pricing API
	t.IdleConnTimeout = 90 * time.Second
	return &http.Client{Transport: t, Timeout: 5 * time.Second} // backstop; per-call ctx is primary
}
```

Create it once at start-up and inject it into the service. Don't build one per request.

## Fix 2: always close (and drain) the body

```go
func (c *PricingClient) Price(ctx context.Context, sku string) (Price, error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, c.base+"/price/"+url.PathEscape(sku), nil)
	if err != nil {
		return Price{}, fmt.Errorf("build request for %s: %w", sku, err)
	}
	resp, err := c.http.Do(req)
	if err != nil {
		return Price{}, fmt.Errorf("price %s: %w", sku, err)
	}
	defer resp.Body.Close() // immediately after the error check, covers every path

	if resp.StatusCode != http.StatusOK {
		_, _ = io.Copy(io.Discard, io.LimitReader(resp.Body, 64<<10)) // allow connection reuse
		return Price{}, &StatusError{SKU: sku, Code: resp.StatusCode}
	}
	var p Price
	if err := json.NewDecoder(io.LimitReader(resp.Body, 1<<20)).Decode(&p); err != nil {
		return Price{}, fmt.Errorf("decode price %s: %w", sku, err)
	}
	return p, nil
}
```

## Fix 3: bounded, owned fan-out with no shared map

Use `errgroup` with `SetLimit`. Each goroutine writes only to **its own index** of a pre-sized slice, so there is no shared mutable map and no channel that can block. The map is built once, after `Wait`, on the single owning goroutine.

```go
const maxSKUConcurrency = 32

func (s *Service) Aggregate(ctx context.Context, skus []string) (map[string]Price, error) {
	ctx, cancel := context.WithTimeout(ctx, 3*time.Second) // derived from the inbound request
	defer cancel()

	prices := make([]Price, len(skus))
	g, ctx := errgroup.WithContext(ctx)
	g.SetLimit(maxSKUConcurrency)
	for i, sku := range skus { // Go 1.22+ per-iteration variables; safe to capture
		g.Go(func() error {
			p, err := s.pricing.Price(ctx, sku)
			if err != nil {
				return err // cancels ctx; in-flight calls abort, queued ones never start
			}
			prices[i] = p
			return nil
		})
	}
	if err := g.Wait(); err != nil {
		return nil, fmt.Errorf("aggregate %d skus: %w", len(skus), err)
	}
	out := make(map[string]Price, len(skus))
	for i, sku := range skus {
		out[sku] = prices[i]
	}
	return out, nil
}
```

`SetLimit` caps in-flight goroutines **per request**. To cap the total across requests, which is what protects the pricing API and the process, share one `semaphore.Weighted` (from `golang.org/x/sync/semaphore`) across the service and `Acquire(ctx, 1)` inside the worker, or rely on `MaxConnsPerHost`. If partial results are acceptable, collect per-SKU errors with `errors.Join` and don't cancel. That's a product decision.

Much better still: if the pricing API has a **batch endpoint**, send 5,000 SKUs as, say, 50 batches of 100. That removes most of the fan-out.

If some other code path really needs a shared map (for example a cache), guard it with a `sync.Mutex` next to the field and comment `// guarded by mu`. Don't use `sync.Map` unless it's an append-mostly cache.

Also set server timeouts (`ReadHeaderTimeout`, `ReadTimeout`, `WriteTimeout`, `IdleTimeout`) and cap the SKU list size per request (with `http.MaxBytesReader` and a `len(skus) <= N` check) so one caller can't request unlimited work.

## Verification

- **Race:** `go test -race -count=50 ./internal/aggregate` with a fake pricing server (`httptest.Server`) that answers concurrently. It must fail on the old code and pass on the new.
- **Concurrency bound:** the fake server counts in-flight requests with an `atomic.Int64` and records the maximum. Assert `max <= maxSKUConcurrency` for a 5,000-SKU request.
- **Leak tests:** add `goleak.VerifyNone(t)` to tests where (a) the server returns 500 for one SKU, (b) the server hangs and the context times out, and (c) the caller cancels midway. No goroutines should outlive the test. Check that `Aggregate` returns within a short injected deadline. On Go 1.23, `testing/synctest` isn't available (it's experimental in 1.24 and GA in 1.25), and the `goroutineleak` profile needs 1.27, so use short real deadlines now and switch to those tools after upgrading.
- **Body closure:** wrap the transport in the test to count bodies opened versus closed on non-200 paths, or assert that the fake server sees connection reuse (`httptrace.GotConnInfo.Reused`).
- **Load test in staging:** at target RPS, `runtime.NumGoroutine()` and open FDs should plateau instead of climbing. Compare goroutine profiles taken 10 minutes apart. The p99 latency and the pricing API's connection count should stay within budget.
- Also run `go vet ./...`, `gofmt -l`, and `govulncheck ./...`.

## Trade-offs and uncertainty

- Lower concurrency makes large requests slower in the worst case: 5,000 SKUs / 32 × per-call latency. Pick the limit from the pricing API's rate limit and the latency SLO, and measure it. The values 32, 64, 3 s and 5 s are starting points, not tuned numbers.
- Fail-fast (`errgroup`) versus partial results changes API behaviour, so agree it with consumers.
- I'm assuming the map is the shared state. If the race report points at a different structure (for example a shared slice being `append`ed to), the same fix applies: single ownership or a mutex.
