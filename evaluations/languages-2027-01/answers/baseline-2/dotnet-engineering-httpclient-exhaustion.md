# Fixing HttpClient exhaustion and async defects in the ASP.NET Core 8 API

## Diagnosis

1. **`new HttpClient()` per request inside `using`.** Disposing the client closes its handler, but the TCP connections sit in `TIME_WAIT` for up to about 240s. Under load you run out of ephemeral ports and get `SocketException (10048/98): Address already in use`. Every request also pays for a fresh DNS lookup, TCP handshake and TLS handshake.
2. **`.Result` / `.Wait()` on async calls (sync-over-async).** Each blocked call holds a thread-pool thread while the I/O is pending. The continuation then needs another pool thread. Under a burst the pool grows only slowly (about 1–2 threads/sec after the minimum), so requests queue, latency spikes, and health checks time out. That's thread-pool starvation. It also wraps failures in `AggregateException`.
3. **`async void` handler with `catch (Exception) {}`.** The caller can't await `async void`. Without the catch, an exception crashes the process. With the empty catch, every failure disappears silently: no log, no metric, no retry.
4. **No `CancellationToken`.** When a client disconnects or times out, the server keeps doing the downstream work, which adds load exactly when the system is already overloaded.

## Fixes

### 1. IHttpClientFactory with a typed client

```csharp
// Program.cs
builder.Services.AddHttpClient<IPricingClient, PricingClient>(c =>
{
    c.BaseAddress = new Uri(builder.Configuration["Pricing:BaseUrl"]!);
    c.Timeout = Timeout.InfiniteTimeSpan;          // let the resilience pipeline own timeouts
})
.ConfigurePrimaryHttpMessageHandler(() => new SocketsHttpHandler
{
    PooledConnectionLifetime = TimeSpan.FromMinutes(2), // pick up DNS changes
    MaxConnectionsPerServer = 100,
})
.AddStandardResilienceHandler();                   // Microsoft.Extensions.Http.Resilience: timeouts, retry w/ jitter, circuit breaker
```

```csharp
public sealed class PricingClient(HttpClient http, ILogger<PricingClient> log) : IPricingClient
{
    public async Task<Price> GetPriceAsync(string sku, CancellationToken ct)
    {
        using var resp = await http.GetAsync($"prices/{Uri.EscapeDataString(sku)}",
                                             HttpCompletionOption.ResponseHeadersRead, ct);
        resp.EnsureSuccessStatusCode();
        return await resp.Content.ReadFromJsonAsync<Price>(ct)
               ?? throw new InvalidOperationException($"Empty price for {sku}");
    }
}
```

The factory pools and recycles handlers, so connections are reused and DNS changes are still respected. A single `static HttpClient` with `SocketsHttpHandler { PooledConnectionLifetime = ... }` is also correct. The factory is better here because it integrates with DI, logging and resilience. Dispose `HttpResponseMessage` (`using var resp`), but never the injected client.

### 2. Async all the way, with cancellation

```csharp
[HttpGet("{sku}")]
public async Task<ActionResult<PriceDto>> Get(string sku, CancellationToken ct) // bound to HttpContext.RequestAborted
{
    var price = await _pricing.GetPriceAsync(sku, ct);
    return Ok(PriceDto.From(price));
}
```

Remove every `.Result`, `.Wait()` and `GetAwaiter().GetResult()` from the request paths, and pass `ct` down through every layer: EF Core (`ToListAsync(ct)`), HttpClient, `Task.Delay(…, ct)`. For minimal APIs, add a `CancellationToken ct` parameter to the handler and it binds automatically. ASP.NET Core has no `SynchronizationContext`, so `ConfigureAwait(false)` isn't needed in app code. Keep it in shared libraries.

If a constructor or sync interface forces the blocking, move the async work out. Use an async factory, `IHostedService.StartAsync` for warm-up, or make the interface async.

### 3. Replace `async void` with observable background work

Whatever the event source (a domain event, a message client callback, `Timer`), don't run fire-and-forget work inside request scope. Queue it to a hosted service:

```csharp
public sealed class WorkQueue
{
    private readonly Channel<WorkItem> _ch = Channel.CreateBounded<WorkItem>(
        new BoundedChannelOptions(1_000) { FullMode = BoundedChannelFullMode.Wait });
    public ValueTask EnqueueAsync(WorkItem item, CancellationToken ct) => _ch.Writer.WriteAsync(item, ct);
    public IAsyncEnumerable<WorkItem> ReadAllAsync(CancellationToken ct) => _ch.Reader.ReadAllAsync(ct);
}

public sealed class WorkProcessor(WorkQueue q, IServiceScopeFactory scopes, ILogger<WorkProcessor> log)
    : BackgroundService
{
    protected override async Task ExecuteAsync(CancellationToken stoppingToken)
    {
        await foreach (var item in q.ReadAllAsync(stoppingToken))
        {
            try
            {
                await using var scope = scopes.CreateAsyncScope();
                await scope.ServiceProvider.GetRequiredService<IHandler>().HandleAsync(item, stoppingToken);
            }
            catch (OperationCanceledException) when (stoppingToken.IsCancellationRequested) { break; }
            catch (Exception ex)
            {
                log.LogError(ex, "Failed processing {ItemId}", item.Id); // + metric / dead-letter
            }
        }
    }
}
```

The event handler becomes a synchronous enqueue, for example `_queue.Writer.TryWrite(item)` with a check of the result. Or it becomes an `async Task` method that its caller awaits. If the framework's signature forces `async void` (as in UI-style events), keep the body to `try { await HandleAsync(e, ct); } catch (Exception ex) { log.LogError(ex, ...); }`. Never leave the catch empty, and catch specific exceptions where you can recover.

## Verification

- **Unit tests** for `PricingClient` with a fake `HttpMessageHandler`:
  - A non-success status throws `HttpRequestException`.
  - A cancelled token throws `OperationCanceledException` and the handler sees `ct.IsCancellationRequested`.
  - The response is disposed (track it in the fake).
- **Integration tests** with `WebApplicationFactory<Program>` and WireMock.Net as the downstream:
  - Fire 2,000 concurrent requests and assert no `SocketException`. WireMock's connection count should stay around `MaxConnectionsPerServer`, not 2,000.
  - Cancel the client request mid-flight and assert that WireMock saw the downstream request aborted, or that the handler logged a cancellation.
- **Background processor test:** a handler that throws must produce a logged error (assert via `FakeLogger` from `Microsoft.Extensions.Diagnostics.Testing`), and the processor must keep processing the next item.
- **Load test** (k6 or NBomber) before and after, watching these signals:
  - `dotnet-counters monitor -n <app> System.Runtime` for `threadpool-thread-count` and `threadpool-queue-length`. These should stay flat, not climb.
  - `netstat -an | find "TIME_WAIT" /c` (or `ss -s`). This should stay roughly constant.
  - p99 latency and error rate.
- **Static guards:** enable the `Microsoft.VisualStudio.Threading.Analyzers` rules (VSTHRD002 blocks on async, VSTHRD100 avoids async void, VSTHRD200), CA2016 (forward the CancellationToken), and CA2000. Treat them as errors in CI.

## Trade-offs and uncertainty

- The standard resilience handler's default retries can amplify load on a struggling downstream. Limit retries to idempotent calls and tune the attempt timeout and total timeout to your SLA.
- A bounded channel applies backpressure. Decide whether a full queue should wait, drop, or return 503. Work queued in memory is lost on crash, so use a durable queue (Service Bus, SQS, outbox table) if the events matter.
- `PooledConnectionLifetime` of 2 minutes balances DNS freshness against reconnect cost. Adjust it if the downstream sits behind rapidly changing IPs.
- Raising `ThreadPool.SetMinThreads` only masks starvation. Use it as a stop-gap while the sync-over-async removal rolls out, not as the fix.
- I assumed the event source and the downstream API. The exact shape of the `async void` replacement depends on what raises the event.
