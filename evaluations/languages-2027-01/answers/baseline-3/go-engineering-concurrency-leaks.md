# Go aggregation service: map race, goroutine leak, unbounded fan-out

## Diagnosis

1. **`fatal error: concurrent map writes`.** The per-SKU goroutines write results into a shared `map[string]Price` with no synchronization. Go's runtime detects this and aborts the whole process. It is not a recoverable panic, so `recover()` won't help. It's intermittent because it depends on scheduling.
2. **Goroutine growth.** Three likely causes, probably combined:
   - `http.DefaultClient` has **no timeout**. When the pricing API stalls, each goroutine blocks forever on the connection.
   - On non-200 responses `resp.Body` is never closed. The connection can't go back to the pool, and its transport read/write goroutines stay alive. File descriptors leak too.
   - Fan-out results are probably sent on an unbuffered channel. If the handler returns early (first error, or client disconnect), the remaining senders block forever.
3. **Unbounded fan-out.** 5,000 goroutines per request, multiplied by concurrent requests, overwhelms the pricing API and the local socket/FD limits. `DefaultTransport` has `MaxIdleConnsPerHost = 2`, so most requests open new connections and then churn them into TIME_WAIT.

## Fix

### 1. Dedicated client with timeouts and pooling

```go
func newPricingClient() *http.Client {
    t := http.DefaultTransport.(*http.Transport).Clone()
    t.MaxIdleConns = 200
    t.MaxIdleConnsPerHost = 64
    t.MaxConnsPerHost = 64
    t.IdleConnTimeout = 90 * time.Second
    t.ResponseHeaderTimeout = 5 * time.Second
    return &http.Client{Transport: t, Timeout: 10 * time.Second}
}
```

Create it once and inject it into the service, rather than using a package global.

### 2. Always close the body, and respect the context

```go
func (c *PricingClient) Price(ctx context.Context, sku string) (Price, error) {
    req, err := http.NewRequestWithContext(ctx, http.MethodGet, c.base+"/prices/"+url.PathEscape(sku), nil)
    if err != nil { return Price{}, err }
    resp, err := c.http.Do(req)
    if err != nil { return Price{}, fmt.Errorf("pricing %s: %w", sku, err) }
    defer resp.Body.Close()
    if resp.StatusCode != http.StatusOK {
        // drain a bounded amount so the connection can be reused
        _, _ = io.Copy(io.Discard, io.LimitReader(resp.Body, 64<<10))
        return Price{}, fmt.Errorf("pricing %s: status %d", sku, resp.StatusCode)
    }
    var p Price
    if err := json.NewDecoder(io.LimitReader(resp.Body, 1<<20)).Decode(&p); err != nil {
        return Price{}, fmt.Errorf("pricing %s: decode: %w", sku, err)
    }
    return p, nil
}
```

The `defer` sits immediately after the error check, so every path closes the body.

### 3. Bounded fan-out, no shared-map race

Use `golang.org/x/sync/errgroup` with `SetLimit`, and have each goroutine write to its own slice index, so no shared map is written concurrently:

```go
func (s *Service) Aggregate(ctx context.Context, skus []string) (map[string]Price, error) {
    ctx, cancel := context.WithTimeout(ctx, 15*time.Second)
    defer cancel()

    prices := make([]Price, len(skus))
    g, ctx := errgroup.WithContext(ctx)
    g.SetLimit(s.concurrency) // e.g. 32, from config
    for i, sku := range skus { // Go 1.22+: per-iteration loop vars
        g.Go(func() error {
            p, err := s.pricing.Price(ctx, sku)
            if err != nil { return err }
            prices[i] = p // distinct index per goroutine: no race
            return nil
        })
    }
    if err := g.Wait(); err != nil { return nil, err }

    out := make(map[string]Price, len(skus))
    for i, sku := range skus { out[sku] = prices[i] }
    return out, nil
}
```

- `SetLimit` blocks `g.Go` once the limit is reached, so each request has at most N in-flight calls.
- `errgroup.WithContext` cancels the remaining calls on the first error, and `Wait` guarantees every goroutine has exited before the function returns. Nothing leaks.
- If partial results are acceptable, don't return the error from `Go`. Record it per SKU and return a partial result with an error list.
- For a global limit across requests, share a `semaphore.Weighted` (from `x/sync/semaphore`) in the service, acquired with `ctx`. Otherwise 100 concurrent requests × 32 is still 3,200 calls.
- Better still, if the pricing API has a batch endpoint, chunk SKUs into batches of about 100. That cuts 5,000 calls to 50.
- Deduplicate SKUs before fanning out, and consider `singleflight` across concurrent requests for hot SKUs.
- Cap the request size at the handler. Reject more than 5,000 SKUs with 400 or 413.

If some other shared map truly needs concurrent writes (a cache, for example), protect it with a `sync.Mutex`, or use `sync.Map` for read-mostly caches.

## Verification

- **Race detector**: `go test -race ./...`, with a test that aggregates 1,000 SKUs against an `httptest.Server`. It reports the original bug deterministically and passes after the fix. Run `-race` in CI.
- **Leak test**: `go.uber.org/goleak` with `defer goleak.VerifyNone(t)` in tests that cover success, a 500 response, a slow server combined with context cancellation, and an error on the first SKU.
- **Body-close test**: the fake server returns 500, and you count connections with `httptest.Server.Config.ConnState`, or wrap the transport to track open bodies. Assert connections are reused and none stay open.
- **Concurrency bound test**: the fake server increments an atomic in-flight counter, records the max and sleeps briefly. Assert `max <= limit`.
- **Timeout test**: the server sleeps longer than the client timeout. Assert `Aggregate` returns `context.DeadlineExceeded` or a timeout error within the deadline, and goleak stays clean.
- **Lint**: the `bodyclose` and `noctx` linters in golangci-lint.
- **Production**: expose `runtime.NumGoroutine()` as a metric, enable `net/http/pprof` on an internal port, and run a load test. The goroutine count should plateau rather than climb; `/debug/pprof/goroutine?debug=2` should show no stacks stuck in `readLoop` or `chan send`.

## Trade-offs and uncertainty

- The limit (32/64) trades latency for protection. At 5,000 SKUs × 50 ms with 32 workers, one request takes about 8 s, which makes the batch endpoint, or caching with a TTL, important. Tune against the pricing API's rate limit, not against guesses.
- Fail-fast versus partial results is a product decision.
- The client timeouts are placeholders; derive them from the pricing API's SLO.
- I assumed the map race is in the fan-out. If the map is a long-lived cache shared across requests, it needs a mutex too. The race detector output will pinpoint it.
