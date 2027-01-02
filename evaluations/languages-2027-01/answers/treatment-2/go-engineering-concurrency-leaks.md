# Aggregation service: concurrent map writes, goroutine leak, unbounded fan-out

## Diagnosis

These are three separate defects. They make each other worse under load.

1. **Crash (`fatal error: concurrent map writes`).** The per-SKU goroutines write into a shared `map[string]Price` (or a shared slice via `append`) with no synchronisation. This is a runtime check, not a panic, so it **cannot be recovered**. The whole process dies, which is why it looks intermittent: it only fires when two writes actually overlap. `go test -race` would have reported it.
2. **Goroutine growth.** There are two leak paths:
   - On a non-200 response the body is never closed. The transport can't reuse or release the connection, so each leaked response pins a connection and its read/write goroutines. At this volume that means more goroutines, file descriptors and memory with every request.
   - `http.DefaultClient` has **no timeout**. When the pricing API slows down, calls (and the goroutines making them) hang indefinitely. If results are sent on an unbuffered channel and the collector returns early (on the first error or a request timeout), the remaining senders block forever.
3. **Unbounded fan-out.** One goroutine per SKU (up to 5,000) per request, multiplied by concurrent requests, means tens of thousands of simultaneous outbound calls. The result is exhausted sockets, ephemeral ports and the upstream's rate limits, and more slow calls feed back into defect 2.

## Fix 1: a dedicated, configured HTTP client

```go
func newPricingClient() *http.Client {
	t := http.DefaultTransport.(*http.Transport).Clone()
	t.MaxIdleConnsPerHost = 64 // default is 2: forces constant reconnects under fan-out
	t.MaxConnsPerHost = 64     // hard cap on sockets to the pricing API
	t.IdleConnTimeout = 90 * time.Second
	return &http.Client{Transport: t, Timeout: 5 * time.Second} // backstop; ctx deadlines are primary
}
```

Inject it into the service with a constructor and don't mutate `http.DefaultClient`, which other packages share.

## Fix 2: always close (and drain) the body

```go
var ErrPricingStatus = errors.New("pricing api status")

func (s *Service) fetchPrice(ctx context.Context, sku string) (Price, error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, s.baseURL+"/prices/"+url.PathEscape(sku), nil)
	if err != nil {
		return Price{}, fmt.Errorf("build request for %s: %w", sku, err)
	}
	resp, err := s.client.Do(req)
	if err != nil {
		return Price{}, fmt.Errorf("fetch price %s: %w", sku, err)
	}
	defer resp.Body.Close() // on every path, immediately after a successful Do
	if resp.StatusCode != http.StatusOK {
		_, _ = io.Copy(io.Discard, io.LimitReader(resp.Body, 64<<10)) // drain so the conn is reusable
		return Price{}, fmt.Errorf("%w: %d for sku %s", ErrPricingStatus, resp.StatusCode, sku)
	}
	var p Price
	if err := json.NewDecoder(io.LimitReader(resp.Body, 1<<20)).Decode(&p); err != nil {
		return Price{}, fmt.Errorf("decode price %s: %w", sku, err)
	}
	return p, nil
}
```

## Fix 3: bounded, owned fan-out with no shared map writes

Each goroutine writes only to its own index in a pre-sized slice. That needs no lock and no channel, so a sender has nothing to block on and can't leak. `errgroup.SetLimit` bounds concurrency, and the group's context cancels the remaining work on the first error or when the caller's deadline expires.

```go
func (s *Service) Aggregate(ctx context.Context, skus []string) (map[string]Price, error) {
	ctx, cancel := context.WithTimeout(ctx, 3*time.Second) // derive from the inbound request
	defer cancel()

	prices := make([]Price, len(skus))
	g, ctx := errgroup.WithContext(ctx)
	g.SetLimit(s.maxConcurrency) // e.g. 32; ≤ MaxConnsPerHost; tune by load test

	for i, sku := range skus { // Go 1.22+ per-iteration loop variables
		g.Go(func() error {
			p, err := s.fetchPrice(ctx, sku)
			if err != nil {
				return err
			}
			prices[i] = p // distinct index per goroutine: no data race
			return nil
		})
	}
	if err := g.Wait(); err != nil {
		return nil, fmt.Errorf("aggregate %d skus: %w", len(skus), err)
	}

	out := make(map[string]Price, len(skus)) // single-goroutine map construction
	for i, sku := range skus {
		out[sku] = prices[i]
	}
	return out, nil
}
```

Notes:

- `SetLimit` makes `g.Go` block once the limit is reached, so no more than `maxConcurrency` goroutines ever exist per request. That bounds the per-request count, not the total across requests. To cap total outbound calls across all concurrent requests, use a shared `semaphore.Weighted` (or a channel semaphore) held on `Service`, acquired with `ctx` so waiting also honours cancellation.
- If partial results are acceptable (for example "price unavailable" for some SKUs), don't return the error from `g.Go`. Record a per-index error instead, and use `errors.Join` for reporting.
- Better still, if the pricing API has a **batch endpoint**, chunk the SKUs (for example 100 per call). 5,000 calls become 50, and that usually beats any concurrency tuning.
- If a shared cache map is genuinely needed across requests, protect it with a `sync.Mutex` held only around map access (never during I/O), or use `sync.Map` for write-once/read-mostly keys.
- Cap the number of SKUs per request at the API edge and reject oversized requests with 413/400, so one caller can't monopolise the service.

## Verification

1. **Race detector**: `go test -race -count=50 ./internal/aggregate`. The old code should report `WARNING: DATA RACE` on the map write, and the fixed code should pass. Add a CI job with `CGO_ENABLED=1` for `-race`.
2. **Concurrency bound test**: an `httptest.Server` whose handler increments an `atomic.Int64` in-flight counter, records the maximum, sleeps briefly and decrements. Call `Aggregate` with 5,000 SKUs and assert `max <= maxConcurrency`.
3. **Leak test**: use `go.uber.org/goleak` (`defer goleak.VerifyNone(t)`) in tests where the fake server returns 500s, returns errors mid-batch, and where the caller's context is cancelled. Then assert that `Aggregate` returns promptly and no goroutines remain. Cover the non-200 path specifically. On the old code the leak test should fail or the connection count should grow. Check this with `httptest.Server.Config.ConnState` counting `StateNew` connections, which should stay at or below the pool size.
4. **Timeout test**: the handler blocks until the request context is done. Assert that `Aggregate` returns an error wrapping `context.DeadlineExceeded` within the deadline. `testing/synctest` (Go 1.25+) won't work with real sockets, so on 1.23 use a short real deadline.
5. **Load test in staging**: watch `runtime.NumGoroutine()` (or `/sched/goroutines:goroutines`), open FDs and outbound connection counts under constant load. They should plateau rather than climb. Take `/debug/pprof/goroutine?debug=1` twice a few minutes apart, on an internal-only listener, and confirm no stack's count keeps growing.
6. `go vet ./...` (lostcancel, copylocks) and `gofmt` should be clean.

## Trade-offs and uncertainty

- **Concurrency limit**: a lower limit protects the upstream and the service's memory but raises request latency (5,000 / 32 × per-call latency). Choose it from the upstream's rate limits and a latency budget, measured in a load test, not guessed. The numbers above are starting points.
- **Fail-fast vs partial results** is a product decision. `errgroup` fails fast by default.
- The 5 s client timeout is a backstop. Per-request context deadlines should normally be tighter, and retries with backoff, if you add them, must live within the same deadline.
- The leak paths listed are the most likely causes for this code. Confirm them with a goroutine profile diff from production before and after, because other unowned goroutines (tickers, background refreshers) could also contribute.
