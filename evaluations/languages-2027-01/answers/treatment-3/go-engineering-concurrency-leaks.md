# Aggregation service: crash, goroutine leak and unbounded fan-out

## Diagnosis

The three symptoms come from one pattern. Each request fans out one goroutine per SKU. Each goroutine calls the pricing API and writes into a shared map.

1. **`fatal error: concurrent map writes`**: several goroutines write the same `map[string]Price` with no synchronisation. This is a runtime check, not a panic. `recover` cannot catch it, and it kills the whole process, taking every in-flight request with it. It is intermittent because it only fires when two writes actually overlap.
2. **Unbounded goroutine growth**, from three sources that make each other worse:
   - `http.DefaultClient` has **no timeout**. When the pricing API stalls, goroutines block in `Do` indefinitely.
   - Bodies of non-200 responses are never closed. The connection is never returned to the pool, and the transport's read/write goroutines for that connection stay alive. The transport then dials new connections, which means more goroutines and more file descriptors.
   - Typically the collector returns early (on error or request timeout) while workers still block sending on an unbuffered results channel. Those senders leak forever. I have not seen the exact collector code, but this is the common shape, and a goroutine profile will confirm or rule it out.
3. **Unbounded fan-out**: 5,000 goroutines per request × N concurrent requests means tens of thousands of simultaneous calls against one upstream. That exhausts sockets, trips upstream rate limits, and produces more slow responses, which feed the leak in point 2.

### Confirming it before changing code

```text
go test -race -count=50 ./internal/aggregate        # reproduces the map race deterministically
curl -s 'http://127.0.0.1:6060/debug/pprof/goroutine?debug=1' > g1.txt
# wait a few minutes under load
curl -s 'http://127.0.0.1:6060/debug/pprof/goroutine?debug=1' > g2.txt
```

Compare the stack counts. The growing stacks should be `net/http.(*persistConn).readLoop`/`writeLoop` (unclosed bodies) and `chan send` in the fan-out closure (abandoned senders). Serve pprof only on a loopback admin listener.

## Fix 1: a dedicated, configured HTTP client

```go
func NewPricingClient(baseURL string) *PricingClient {
	tr := http.DefaultTransport.(*http.Transport).Clone()
	tr.MaxIdleConnsPerHost = 64   // default 2 causes connection churn at this fan-out
	tr.MaxConnsPerHost = 64       // hard cap on sockets to the upstream
	tr.IdleConnTimeout = 90 * time.Second
	return &PricingClient{
		base: baseURL,
		hc:   &http.Client{Transport: tr, Timeout: 5 * time.Second}, // backstop; per-call ctx is primary
	}
}

func (c *PricingClient) Price(ctx context.Context, sku string) (Price, error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet,
		c.base+"/prices/"+url.PathEscape(sku), nil)
	if err != nil {
		return Price{}, fmt.Errorf("build request for %s: %w", sku, err)
	}
	resp, err := c.hc.Do(req)
	if err != nil {
		return Price{}, fmt.Errorf("price %s: %w", sku, err)
	}
	defer resp.Body.Close() // on every path, including non-200

	if resp.StatusCode != http.StatusOK {
		_, _ = io.Copy(io.Discard, io.LimitReader(resp.Body, 64<<10)) // drain so the conn is reused
		return Price{}, &StatusError{SKU: sku, Code: resp.StatusCode}
	}
	var p Price
	if err := json.NewDecoder(io.LimitReader(resp.Body, 1<<20)).Decode(&p); err != nil {
		return Price{}, fmt.Errorf("decode price %s: %w", sku, err)
	}
	return p, nil
}
```

The `defer` goes immediately after the error check on `Do`, so every return path closes the body. `StatusError` is a typed error, so callers can use `errors.As` and decide whether to retry, for example on 429 or 503.

## Fix 2: bounded fan-out, no shared map, owned goroutines

Use `errgroup` with `SetLimit`, write into a pre-sized slice **by index** so no lock is needed, and tie everything to the request context:

```go
const maxInFlight = 32 // per request; tune against upstream rate limits

func (s *Service) Aggregate(ctx context.Context, skus []string) (map[string]Price, error) {
	ctx, cancel := context.WithTimeout(ctx, 3*time.Second)
	defer cancel()

	prices := make([]Price, len(skus)) // each goroutine writes only its own index
	g, ctx := errgroup.WithContext(ctx)
	g.SetLimit(maxInFlight) // g.Go blocks when the limit is reached: backpressure, not 5,000 goroutines

	for i, sku := range skus { // Go 1.22+ per-iteration loop vars; safe to capture
		g.Go(func() error {
			p, err := s.pricing.Price(ctx, sku)
			if err != nil {
				return err // cancels ctx; in-flight calls abort, queued ones never start
			}
			prices[i] = p
			return nil
		})
	}
	if err := g.Wait(); err != nil { // waits for every started goroutine: none outlive the request
		return nil, fmt.Errorf("aggregate %d skus: %w", len(skus), err)
	}

	out := make(map[string]Price, len(skus)) // built by one goroutine after Wait
	for i, sku := range skus {
		out[sku] = prices[i]
	}
	return out, nil
}
```

Why this removes all three defects:

- **Crash**: the map is written only by the calling goroutine after `Wait`. Writes to distinct slice elements do not race, and `Wait` provides the happens-before edge for the reads.
- **Leak**: no results channel, so no abandoned senders. Every goroutine is waited for. Context cancellation plus the client timeout bound each call. Bodies are closed and drained.
- **Fan-out**: at most 32 goroutines per request. `MaxConnsPerHost` additionally caps sockets across all requests.

If partial results are acceptable (some SKUs priced, others marked unavailable), return `nil` from the closure and record per-SKU errors in a parallel `[]error` slice, then combine them with `errors.Join`. That is a product decision. Also consider whether the pricing API offers a **batch endpoint**. Replacing 5,000 calls with 50 batches of 100 is a bigger win than any concurrency tuning.

For global protection across requests (say 100 concurrent requests × 32 = 3,200 calls), add a process-wide `semaphore.Weighted` or a `rate.Limiter` in `PricingClient`. Each call acquires it with `ctx`, so waiting also respects cancellation.

## Verification

1. **Race test**: a test with 5,000 SKUs against an `httptest.Server` returning random delays, run as `go test -race -count=20`. It must pass. The old code fails within a few iterations.
2. **Bound test**: the fake server increments an `atomic.Int64` for in-flight calls and records the maximum. Assert `max <= maxInFlight`.
3. **Leak tests**, using `go.uber.org/goleak` (`defer goleak.VerifyNone(t)`) in:
   - the upstream returns 500 for every call (checks the body close path);
   - the upstream hangs and the test context is cancelled after 50 ms (checks cancellation);
   - the first SKU fails (checks that early exit does not strand workers).
   On Go 1.23, inject short timeouts rather than sleeping. After upgrading to Go 1.25 or later, `testing/synctest` can run these tests on a fake clock.
4. **Body-close test**: wrap the transport with a `RoundTripper` that counts bodies opened and closed. Assert they are equal after non-200 responses.
5. **Load soak** in staging: run constant load for 30 minutes and watch `/sched/goroutines:goroutines` and open FDs. Both should plateau. Compare p99 latency and upstream error rate before and after.
6. **Gates**: `go vet ./...` (including `lostcancel`), `go test -race ./...`, and `govulncheck ./...`.

## Trade-offs and uncertainty

- `maxInFlight = 32` and the timeouts are starting points. Set them from the upstream's rate limit and latency SLO, and measure. Too low a limit increases request latency, since 5,000 SKUs / 32 × p50 latency is the critical path.
- First-error cancellation fails the whole aggregation on one bad SKU. Partial results may be preferred.
- A `sync.Mutex` around the map would also stop the crash, but it keeps the unbounded fan-out and the leak. It only addresses the symptom.
- I have assumed the leak involves a results channel. If `g1`/`g2` show a different growing stack, fix that site by the same ownership rule: every goroutine has an owner that waits for it and a way to stop it.
