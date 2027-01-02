# Fixing the crash, leak and unbounded fan-out in the aggregation service

## Diagnosis

1. **`fatal error: concurrent map writes`.** The per-SKU goroutines write into a shared `map[string]Price` without synchronisation. Go's map race detector turns this into an unrecoverable fatal error: `recover` can't catch it and the process dies. It's intermittent because it depends on scheduling.
2. **Goroutine growth.** There are several compounding causes:
   - `http.DefaultClient` has **no timeout**. When the pricing API stalls, every goroutine waits forever.
   - `resp.Body` isn't closed on non-200 responses. The connection can't go back to the pool, the transport keeps its read/write goroutines alive, and file descriptors leak.
   - The request context isn't propagated. When a client disconnects, its 5,000 sub-calls keep running.
   - The likely pattern is workers sending on an unbuffered channel after the collector has returned early on an error. Those senders block forever.
3. **Unbounded fan-out.** 5,000 goroutines per request, each opening a connection, means N concurrent requests produce 5,000·N outbound calls. That exhausts sockets and hammers the upstream, which then slows down and makes problem 2 worse.

## Fixes

### A dedicated, bounded HTTP client

```go
func newPricingClient() *http.Client {
    t := http.DefaultTransport.(*http.Transport).Clone()
    t.MaxIdleConns = 200
    t.MaxIdleConnsPerHost = 64   // default 2 forces constant reconnects
    t.MaxConnsPerHost = 64       // hard cap on sockets to pricing API
    t.IdleConnTimeout = 90 * time.Second
    return &http.Client{Transport: t, Timeout: 5 * time.Second} // backstop; ctx is primary
}
```

### Always close and drain the body, and respect the context

```go
func (c *PricingClient) Price(ctx context.Context, sku string) (Price, error) {
    req, err := http.NewRequestWithContext(ctx, http.MethodGet, c.base+"/prices/"+url.PathEscape(sku), nil)
    if err != nil {
        return Price{}, err
    }
    resp, err := c.http.Do(req)
    if err != nil {
        return Price{}, fmt.Errorf("pricing %s: %w", sku, err)
    }
    defer resp.Body.Close()

    if resp.StatusCode != http.StatusOK {
        _, _ = io.Copy(io.Discard, io.LimitReader(resp.Body, 64<<10)) // allow conn reuse
        return Price{}, fmt.Errorf("pricing %s: status %d", sku, resp.StatusCode)
    }
    var p Price
    if err := json.NewDecoder(io.LimitReader(resp.Body, 1<<20)).Decode(&p); err != nil {
        return Price{}, fmt.Errorf("pricing %s: decode: %w", sku, err)
    }
    return p, nil
}
```

`defer resp.Body.Close()` goes straight after the error check, so it covers every path.

### Bounded fan-out with errgroup, and no shared-map writes

```go
import "golang.org/x/sync/errgroup"

const maxConcurrentPerRequest = 32

func (s *Service) Aggregate(ctx context.Context, skus []string) (map[string]Price, error) {
    ctx, cancel := context.WithTimeout(ctx, 10*time.Second)
    defer cancel()

    results := make([]Price, len(skus)) // each goroutine writes only its own index: no race
    g, ctx := errgroup.WithContext(ctx)
    g.SetLimit(maxConcurrentPerRequest)

    for i, sku := range skus { // Go 1.22+: per-iteration loop vars, no capture bug
        g.Go(func() error {
            p, err := s.pricing.Price(ctx, sku)
            if err != nil {
                return err
            }
            results[i] = p
            return nil
        })
    }
    if err := g.Wait(); err != nil {
        return nil, err
    }
    out := make(map[string]Price, len(skus))
    for i, sku := range skus {
        out[sku] = results[i]
    }
    return out, nil
}
```

- `SetLimit` blocks `g.Go` once 32 goroutines are in flight, so a request has at most 32 goroutines instead of 5,000.
- Because each goroutine writes only its own slice index, the map needs no mutex. Only the one goroutine that builds `out` touches it. If partial results are acceptable, collect per-SKU errors into a parallel `[]error` and return `errors.Join`, not fail-fast.
- `errgroup.WithContext` cancels the remaining calls on the first error. Because the parent context is the request context, a client disconnect cancels everything too.
- Per-request limits still multiply with request concurrency. The transport's `MaxConnsPerHost` is the **global** cap. Alternatively, share a `semaphore.Weighted` across requests. If the pricing API has a batch endpoint (`POST /prices` with 100–500 SKUs), use it. That removes most of the fan-out and is usually the biggest win.

If you must keep a shared map (for example a cache), guard it with `sync.Mutex`. Use `sync.Map` only for the append-only or disjoint-key patterns it's designed for.

## Verification

- **Race detector.** Run `go test -race ./...` with a test that aggregates 5,000 SKUs against an `httptest.Server`. It should report the race on the old code and pass on the new code.
- **Bounded concurrency test.** The fake server tracks in-flight requests with an `atomic.Int64` and records the maximum. Assert `max <= maxConcurrentPerRequest`.
- **Body-close and leak test.** The fake server returns 500 for half the SKUs. Use `go.uber.org/goleak` (`defer goleak.VerifyNone(t)`) to check no goroutines survive after `Aggregate` returns. Also wrap the transport to count `Body.Close()` calls against responses.
- **Cancellation test.** The fake server sleeps 30s. Cancel the context after 50ms, then assert `Aggregate` returns `context.Canceled` within about 100ms and `goleak` is clean.
- **Timeout test.** A hanging upstream with no cancellation must hit the 5s/10s deadline rather than hang.

```go
func TestAggregateBoundsConcurrency(t *testing.T) {
    defer goleak.VerifyNone(t)
    var inflight, peak atomic.Int64
    srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
        n := inflight.Add(1); defer inflight.Add(-1)
        for { p := peak.Load(); if n <= p || peak.CompareAndSwap(p, n) { break } }
        time.Sleep(2 * time.Millisecond)
        if strings.HasSuffix(r.URL.Path, "7") { w.WriteHeader(500); return }
        fmt.Fprint(w, `{"amount":100}`)
    }))
    defer srv.Close()
    // ... build service with srv.URL, call Aggregate with 5000 skus; expect error, peak <= 32
}
```

- **In production.** Expose `runtime.NumGoroutine()` as a metric, enable `net/http/pprof` on an internal port, and load-test with k6 or vegeta. Goroutine count and open file descriptors should plateau rather than climb.

## Trade-offs and uncertainty

- A limit of 32 per request with a 64-connection global cap is a starting point. Tune it from the upstream's rate limits and latency, since throughput is roughly limit / p50 latency.
- Fail-fast vs. partial results is a product decision. Fail-fast is cheaper on upstream load.
- Retries (with jitter, idempotent GETs only, a budget per request) and a circuit breaker help resilience but are out of scope. Add them carefully, because they multiply load.
- I inferred the exact leak source from the symptoms. Confirm it with a goroutine dump (`/debug/pprof/goroutine?debug=2`). Stacks parked in `net/http.(*persistConn).readLoop`, or on channel sends, will show which cause dominates.
