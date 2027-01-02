# Go aggregation service: map race, goroutine leak and unbounded fan-out

## Diagnosis

1. **`fatal error: concurrent map writes`.** The per-SKU goroutines write results into a shared `map[string]Price` without synchronisation. Go's runtime detects this and aborts the process. It is not a recoverable panic, so `recover()` won't help.
2. **The goroutine count keeps growing.** This has several likely causes that feed each other:
   - `http.DefaultClient` has **no timeout**. A slow or hung pricing API blocks goroutines indefinitely.
   - `resp.Body` isn't closed on non-200 responses. The connection can't go back to the pool, and its read loop goroutines (`persistConn.readLoop`/`writeLoop`) stay alive. File descriptors leak too.
   - Workers probably send to an unbuffered results channel that nobody reads once the handler returns early (on error or timeout). The senders block forever.
   - No `context` is propagated, so client disconnects and deadlines never cancel the work.
3. **Unbounded fan-out.** Up to 5,000 goroutines per request, times concurrent requests, means tens of thousands of in-flight HTTP calls. That exhausts ephemeral ports and `MaxIdleConnsPerHost` (default 2, which causes connection churn) and overwhelms the pricing API, making timeouts and leaks worse.

## Confirm the diagnosis first

- `go test -race ./...` and a load test against a binary built with `-race` will show the map race with both stacks.
- Expose `net/http/pprof` on an internal port, then run `curl localhost:6060/debug/pprof/goroutine?debug=1` under load. You expect thousands of goroutines parked in `net/http.(*persistConn).readLoop`, in `chan send`, or in `net.(*conn).Read`.
- Watch `runtime.NumGoroutine()` and open FDs as metrics.

## Fixes

### 1. A dedicated, configured HTTP client

```go
func newPricingClient() *http.Client {
    t := http.DefaultTransport.(*http.Transport).Clone()
    t.MaxIdleConns = 100
    t.MaxIdleConnsPerHost = 64   // match the concurrency limit below
    t.MaxConnsPerHost = 64
    t.IdleConnTimeout = 90 * time.Second
    return &http.Client{Transport: t, Timeout: 5 * time.Second}
}
```

Create it once and inject it. `Client.Timeout` is a backstop; per-call deadlines come from the context.

### 2. Always close and drain the body

```go
func (c *PricingClient) Price(ctx context.Context, sku string) (Price, error) {
    req, err := http.NewRequestWithContext(ctx, http.MethodGet, c.base+"/price/"+url.PathEscape(sku), nil)
    if err != nil {
        return Price{}, err
    }
    resp, err := c.http.Do(req)
    if err != nil {
        return Price{}, fmt.Errorf("price %s: %w", sku, err)
    }
    defer resp.Body.Close()
    if resp.StatusCode != http.StatusOK {
        _, _ = io.Copy(io.Discard, io.LimitReader(resp.Body, 64<<10)) // allow conn reuse
        return Price{}, fmt.Errorf("price %s: status %d", sku, resp.StatusCode)
    }
    var p Price
    if err := json.NewDecoder(io.LimitReader(resp.Body, 1<<20)).Decode(&p); err != nil {
        return Price{}, fmt.Errorf("price %s: decode: %w", sku, err)
    }
    return p, nil
}
```

`defer resp.Body.Close()` comes straight after the error check and covers *every* path.

### 3. Bounded fan-out with cancellation and no shared-map race

`golang.org/x/sync/errgroup` with `SetLimit` gives bounded concurrency, context cancellation and error propagation. Each worker writes to its own slice index, so no lock is needed.

```go
func (s *Service) Aggregate(ctx context.Context, skus []string) (map[string]Price, error) {
    ctx, cancel := context.WithTimeout(ctx, 10*time.Second)
    defer cancel()

    prices := make([]Price, len(skus))
    g, gctx := errgroup.WithContext(ctx)
    g.SetLimit(s.concurrency) // e.g. 32-64, configurable

    for i, sku := range skus { // Go 1.22+: per-iteration loop vars
        g.Go(func() error {
            p, err := s.pricing.Price(gctx, sku)
            if err != nil {
                return err
            }
            prices[i] = p // distinct index per goroutine: no race
            return nil
        })
    }
    if err := g.Wait(); err != nil {
        return nil, err
    }
    out := make(map[string]Price, len(skus))
    for i, sku := range skus {
        out[sku] = prices[i]
    }
    return out, nil
}
```

If partial results are acceptable, use plain `errgroup.Group` with `SetLimit`, collect per-item errors into a second slice, and don't cancel on the first failure. If you want to keep a map, guard it with a `sync.Mutex`. Avoid `sync.Map` here; it is tuned for different access patterns.

`SetLimit` makes `g.Go` block when the limit is reached, so the loop itself applies backpressure. In total each request has at most `limit` goroutines and no orphaned senders. `Wait` doesn't return until every goroutine has finished.

### 4. Limit concurrency across the whole process

A per-request limit still multiplies with request concurrency. Share a `semaphore.Weighted` (from `golang.org/x/sync/semaphore`) or a rate limiter (`golang.org/x/time/rate`) in the pricing client, so the total load on the pricing API is bounded no matter how many requests arrive:

```go
if err := c.sem.Acquire(ctx, 1); err != nil { return Price{}, err }
defer c.sem.Release(1)
```

Better still, if the pricing API has a **batch endpoint**, 5,000 SKUs become about 50 calls of 100. That removes most of the problem.

### 5. Propagate the request context

The handler passes `r.Context()` into `Aggregate`, so client disconnects cancel outstanding calls.

## Verification

- **Race test:** a unit test with a fake `Pricer` that sleeps randomly across 5,000 SKUs, run with `go test -race -count=20`. It must pass with no race report.
- **Leak test:** use `go.uber.org/goleak` in `TestMain` (`goleak.VerifyTestMain(m)`) or per test with `defer goleak.VerifyNone(t)`. Cover the success path, the first-error path, context cancellation mid-flight, and non-200 responses from an `httptest.Server`.
- **Concurrency bound test:** the fake pricer increments an atomic in-flight counter and records the maximum. Assert `max <= limit`.
- **Body close test:** the `httptest.Server` returns 500. Wrap the transport to count `Body.Close` calls, or check that `httptest.Server.Close()` doesn't hang on active connections.
- **Timeout test:** the server sleeps longer than the deadline. Assert that `Aggregate` returns `context.DeadlineExceeded` within the timeout plus a margin, and that goleak reports nothing.
- **Load test:** (k6/vegeta) before and after. Goroutine count and FD count should plateau, p99 latency should stay stable, and there should be no crashes. Keep pprof or runtime metrics on the dashboard.

## Trade-offs and uncertainty

- **Choosing the concurrency limit** trades latency for upstream load. 5,000 SKUs at a limit of 64 with about 50 ms per call takes roughly 4 s. That may be too slow, which makes batching or caching (with a TTL) the real fix. Tune with load-test data and the pricing API's rate limits.
- **Fail-fast vs partial results** is a product decision. Fail-fast protects consistency; partial results improve availability.
- **Timeouts** (5 s per call, 10 s per request) are placeholders. Align them with the caller's SLO and the pricing API's p99.
- I'm inferring that blocked channel sends contribute to the leak; a goroutine profile will confirm or rule it out. Which code path causes the map race is also inferred from the symptom, so check the `-race` stack traces.
