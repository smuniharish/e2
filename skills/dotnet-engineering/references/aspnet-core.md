# ASP.NET Core

Freshness: last reviewed 2027-01 against the .NET support policy page (updated 2026-12-08: .NET 11.0.1 STS and .NET 10.0.16 LTS current, both supported to 2028-11-14) and the ASP.NET Core documentation for .NET 10 and .NET 11, including the "What's new" pages for both releases. Defaults in this file (OpenAPI version, validation, auth redirects) changed between 10 and 11; confirm against the docs for the target framework in the project file.

Contents: 1. Support policy and version baseline; 2. Hosting model; 3. Middleware pipeline; 4. DI lifetimes; 5. Minimal APIs versus controllers; 6. Authentication and authorisation; 7. Configuration and secrets; 8. Performance; 9. Failure modes and recovery; 10. Verification; 11. Version notes; 12. Limitations.

## 1. Support policy and version baseline

ASP.NET Core ships in the shared framework and follows the .NET support policy; there is no separate ASP.NET Core lifecycle.

| Release | Type | Released | End of support | Use |
|---|---|---|---|---|
| .NET 11 | STS | 2026-11-10 | 2028-11-14 | New features (OpenAPI 3.2 default, async validation, native OpenTelemetry HTTP server attributes) |
| .NET 10 | LTS | 2025-11-11 | 2028-11-14 | Default for services that upgrade once per support cycle |
| .NET 8, .NET 9 | LTS, STS | 2023, 2024 | 2026-11-10 | Out of support; upgrade or record an owned risk exception |

Decision rules:
- STS now gets two years, so .NET 10 and .NET 11 end on the same day. The STS/LTS choice no longer buys a longer window in this pair; choose by feature need and the team's upgrade cadence, not by support length.
- Plan the next move before 2028-05: the final six months of any release receive security fixes only (maintenance phase).
- Support requires the latest patch. Rebuild images monthly (patches land on Patch Tuesday when there is one) and pin the SDK in `global.json` so builds are reproducible between patches.

## 2. Hosting model

| Hosting | Request path | Choose when | Watch for |
|---|---|---|---|
| Kestrel behind a reverse proxy or ingress (Nginx, YARP, cloud load balancer, Kubernetes ingress) | Proxy terminates TLS, forwards to Kestrel | Containers and Linux; the common default | Forwarded headers (below); proxy and Kestrel body-size and timeout limits must agree |
| Kestrel at the edge | Client connects directly | Internal services, gRPC, simple deployments | Kestrel then owns TLS, certificates, HTTP/2 and HTTP/3 settings and request limits |
| IIS in-process (ASP.NET Core Module, default for IIS since 3.0) | App runs inside `w3wp.exe` via the IIS HTTP server | Windows estates already standardised on IIS | One app per application pool; `IClaimsTransformation` is not activated unless authentication services are added |
| IIS out-of-process | IIS proxies to Kestrel | Only when in-process is impossible | Lower throughput than in-process according to Microsoft's tests; an extra hop to operate |
| HTTP.sys | Windows kernel driver | Windows-only features such as Kerberos kernel-mode auth or port sharing | Not available on Linux or in Linux containers |

Forwarded headers: behind any proxy, `UseForwardedHeaders` must run before other middleware, and `ForwardedHeadersOptions` needs `ForwardedHeaders` set (the default is none) and the real proxies in `KnownProxies` or `KnownNetworks`. By default only loopback proxies are trusted and `ForwardLimit` is 1. Getting this wrong either ignores the headers (wrong scheme, broken redirects and cookies marked insecure) or, if you trust everything, lets clients spoof their IP address and bypass IP-based rate limits.

Lifetime: `WebApplication` runs on the generic host. Background work belongs in `BackgroundService`/`IHostedService` with the stopping token honoured; shutdown waits for hosted services only up to the host shutdown timeout, so long jobs need checkpoints or a durable queue.

## 3. Middleware pipeline

Middleware runs in the order registered on the request and in reverse on the response. Order is a security property.

`WebApplication` adds some middleware automatically when you do not: the developer exception page first in Development, `UseRouting` when endpoints exist, `UseAuthentication` when authentication services are registered, `UseAuthorization` when authorisation services are registered, and `UseEndpoints` last. If you call any of them yourself, your position wins; if you need middleware between routing and authentication, call `UseRouting` explicitly.

Typical production order:

```csharp
app.UseForwardedHeaders();          // first: everything after sees the real scheme and client IP
app.UseExceptionHandler();          // with AddProblemDetails for API error bodies
app.UseHsts();                      // non-Development only
app.UseHttpsRedirection();          // skip when TLS ends at the proxy and the proxy redirects
app.UseStaticFiles();               // or MapStaticAssets; before auth if files are public
app.UseRouting();
app.UseCors();                      // after routing, before auth, before response caching
app.UseAuthentication();
app.UseAuthorization();
app.UseRateLimiter();               // after routing when endpoint-specific policies are used
app.UseOutputCache();
app.MapControllers();  // and/or app.MapGroup(...) for Minimal APIs
```

Rules:
- `UseCors`, `UseAuthentication` and `UseAuthorization` must appear in that order. Middleware that reads `HttpContext.User` must come after `UseAuthentication`.
- Endpoint-specific rate-limit policies need `UseRateLimiter` after `UseRouting`; global limiters can run earlier.
- Short-circuiting (`.ShortCircuit()` on an endpoint; from .NET 11 also the `[ShortCircuit]` attribute usable on controllers) runs the endpoint straight after routing and skips authentication, CORS and everything else. Use it only for anonymous, cheap endpoints such as liveness or `robots.txt`.
- Custom middleware constructors are created once: inject only singletons there and take scoped services as `InvokeAsync` parameters (section 4).

## 4. DI lifetimes

| Lifetime | One instance per | Use for | Never |
|---|---|---|---|
| Singleton | Application | Stateless services, caches with bounded size, `HttpClient` handlers via the factory, options | Hold a scoped service (for example `DbContext`) in a field |
| Scoped | Request (or an explicit scope) | `DbContext`, unit of work, per-request user context | Resolve from the root provider or use after the request ends |
| Transient | Resolution | Lightweight stateless helpers | Register heavy or disposable types that get resolved in loops |

Rules:
- A captive dependency (a longer-lived service holding a shorter-lived one) makes a scoped service behave like a singleton: shared `DbContext` across threads, stale user data, `ObjectDisposedException`. Scope validation catches it, but the default host enables `ValidateScopes` only in Development. Enable `ValidateScopes` and `ValidateOnBuild` in CI test hosts as well so staging does not depend on the environment name.
- Background work and singletons that need scoped services create a scope with `IServiceScopeFactory.CreateAsyncScope()` per unit of work and dispose it.
- Do not call `BuildServiceProvider()` inside `ConfigureServices`/builder code; it creates a second container with duplicate singletons.
- The container disposes what it creates; do not dispose injected services yourself.
- Outbound HTTP: `AddHttpClient` (named or typed clients) or one long-lived `HttpClient` with `SocketsHttpHandler.PooledConnectionLifetime`, so DNS changes are picked up. A new `HttpClient` per request exhausts sockets under load.
- Keyed services (`AddKeyedSingleton`, `[FromKeyedServices]`) replace hand-written factories when several implementations of one interface are needed.

## 5. Minimal APIs versus controllers

Microsoft's API guidance recommends Minimal APIs for new HTTP APIs and positions controllers as the alternative.

| Need | Choose | Reason |
|---|---|---|
| New JSON API, microservice, Native AOT target | Minimal APIs with `MapGroup` per resource | Less overhead; the only model compatible with Native AOT (MVC is not supported there) |
| Custom model binders (`IModelBinder`), `IModelValidator`, application parts or conventions, OData | Controllers | Provided natively; replicating them in Minimal APIs is custom code |
| Existing large MVC codebase | Keep controllers; add Minimal API endpoints alongside when useful | Both share routing, auth, DI and OpenAPI; a rewrite buys little |
| Server-rendered HTML | Razor Pages, MVC views or Blazor | Minimal APIs return data, not views |

Minimal API practices:
- Organise with `MapGroup("/orders").RequireAuthorization().WithTags("Orders")` so policies apply per group rather than per endpoint.
- Return `TypedResults` (for example `Results<Ok<OrderDto>, NotFound>`) so OpenAPI metadata matches the code and tests can assert result types.
- Validation: since .NET 10, call `builder.Services.AddValidation()` to validate query, header and body parameters with DataAnnotations and `IValidatableObject`; failures produce a 400 with problem details. .NET 11 adds asynchronous validators (`AsyncValidationAttribute`, `IAsyncValidatableObject`). Without `AddValidation`, nothing is validated; do not assume controller `[ApiController]` behaviour carries over.
- Endpoint filters are the Minimal API equivalent of action filters. From .NET 11, when filters exist they also run after a parameter-binding failure, so a filter can shape the 400 response.
- OpenAPI via `Microsoft.AspNetCore.OpenApi`: .NET 10 generates OpenAPI 3.1; .NET 11 defaults to 3.2 (a breaking change for tools that cannot read it). Pin `options.OpenApiVersion` when client generators or gateways lag.

## 6. Authentication and authorisation

- Register schemes with `AddAuthentication().AddJwtBearer(...)` or `.AddCookie(...)`; for OpenID Connect use `AddOpenIdConnect` with the authorisation code flow. Validate issuer, audience, lifetime and signing keys; do not disable validation to make a test pass.
- Deny by default: set `AuthorizationOptions.FallbackPolicy` to require an authenticated user, then mark public endpoints `AllowAnonymous`. Without a fallback policy, a new endpoint without `[Authorize]` or `RequireAuthorization()` is public.
- Prefer policy-based authorisation (`AddAuthorizationBuilder().AddPolicy(...)`, requirements and handlers) over role strings scattered through code; resource-based checks use `IAuthorizationService.AuthorizeAsync(user, resource, policy)` inside the handler.
- Since .NET 10, cookie-authenticated requests to known API endpoints (controllers with `[ApiController]`, Minimal API JSON endpoints and similar) get 401/403 instead of a login redirect. Check SPA and client code that relied on the redirect when upgrading from 8 or 9.
- Data Protection protects cookies, antiforgery tokens and TempData. The defaults suit one machine only. With several instances or containers, persist the key ring to shared storage (`PersistKeysTo...`), protect it at rest, and set an explicit application name; otherwise users are logged out or get antiforgery failures whenever a request lands on another instance or after a redeploy.
- CORS is not an access control for the server; it only tells browsers which origins may read responses. Never combine `AllowAnyOrigin` with credentials; list origins explicitly.
- Cookie-authenticated form posts need antiforgery validation; bearer-token APIs do not, as long as tokens are not also accepted from cookies.

## 7. Configuration and secrets

Default `WebApplication.CreateBuilder` sources, later overriding earlier: `appsettings.json`, `appsettings.{Environment}.json`, user secrets (Development only), environment variables, command-line arguments.

Rules:
- Bind settings to classes with the options pattern and validate at startup: `AddOptions<T>().BindConfiguration("Section").ValidateDataAnnotations().ValidateOnStart()`. A bad URL or missing connection string then fails the deployment, not the first request.
- Secret Manager (user secrets) is a development convenience: it stores values unencrypted in the user profile and is only loaded in Development. Production secrets come from the platform secret store (for example Azure Key Vault with managed identity, Kubernetes secrets mounted as files, cloud secret managers) or environment variables injected at deploy time.
- Environment variable names use `__` for section separators (`ConnectionStrings__Orders`). Document the operator-facing names.
- Never log `IConfiguration` dumps or options objects containing secrets; redact connection strings in diagnostics.
- `ASPNETCORE_ENVIRONMENT` changes behaviour (developer exception page, scope validation, user secrets). Production images must not default to Development.
- Use `IOptionsMonitor<T>` only when values must change without restart and the consumer handles change safely; `IOptions<T>` is read once.

## 8. Performance

Order of work: measure with `dotnet-counters` and traces (see runtime-async-diagnostics.md), fix blocking and allocation hot spots, then tune.

- Async end to end. A single `.Result` in a request path can starve the thread pool under load; the symptom is rising latency with low CPU and a growing thread-pool queue.
- Stream large bodies instead of buffering; set request body limits deliberately (Kestrel `Limits.MaxRequestBodySize` globally, `[RequestSizeLimit]` or `IHttpMaxRequestBodySizeFeature` per endpoint) and keep them consistent with the proxy.
- Output caching (`AddOutputCache`, `UseOutputCache`) caches on the server with policies and tag-based eviction; response caching middleware only honours HTTP cache headers. Never cache authenticated responses without varying by user.
- Rate limiting (`AddRateLimiter`) protects dependencies; partition by authenticated client id, not by an IP address you have not verified through forwarded headers.
- Response compression: compress at the proxy if it can; in-app compression over HTTPS needs a review for BREACH-style risks with secrets in responses. .NET 11 adds Zstandard support.
- `System.Text.Json` source generation removes reflection cost and is required for Native AOT.
- Native AOT for ASP.NET Core covers Minimal APIs, gRPC and worker services (check the feature compatibility table; some features are partial), not MVC or Blazor Server; the `webapiaot` template uses `CreateSlimBuilder()`. It improves startup and memory, and peak throughput can be lower than JIT with Dynamic PGO. Measure both.
- Observability: .NET 11 emits OpenTelemetry HTTP server semantic-convention attributes natively on the `Microsoft.AspNetCore` activity source, so `AddSource("Microsoft.AspNetCore")` replaces the separate instrumentation package for server spans. Keep route templates, not raw paths, in metric tags.

## 9. Failure modes and recovery

| Symptom | Likely cause | Recovery |
|---|---|---|
| Redirect loops, `http://` links or insecure cookies behind a load balancer | Forwarded headers not processed | `UseForwardedHeaders` first with `ForwardedHeaders` set and the proxy networks listed |
| Client IP in logs is attacker-controlled | All proxies trusted or `ForwardLimit` raised without known networks | Restrict `KnownProxies`/`KnownNetworks`; keep `ForwardLimit` to the real hop count |
| Endpoint unexpectedly public | No fallback policy and a missing `[Authorize]` | Set a fallback policy; add a test that enumerates endpoints and checks authorisation metadata |
| `User` is empty in custom middleware | Middleware registered before `UseAuthentication` | Move it after authentication |
| `ObjectDisposedException` or cross-request data in `DbContext` | Scoped service captured by a singleton or background task | Create a scope per work item; enable `ValidateScopes` and `ValidateOnBuild` in tests |
| Users logged out after deploy or on scale-out | Data Protection keys per instance or per container | Persist and share the key ring; set the application name |
| Invalid input accepted by Minimal APIs | `AddValidation` not called, or attributes on types the generator cannot see | Register validation; add negative tests per endpoint |
| Client generator fails after .NET 11 upgrade | OpenAPI 3.2 default | Pin `OpenApiVersion` to 3.1 until tools support 3.2 |
| SPA login flow breaks after .NET 10 upgrade | API endpoints now return 401/403 instead of redirecting | Handle 401 in the client; do not re-enable redirects for APIs |
| Latency climbs with low CPU | Sync-over-async or blocking I/O | Follow the thread-pool starvation procedure in runtime-async-diagnostics.md |

## 10. Verification

- Integration tests through `WebApplicationFactory<Program>` with `ConfigureTestServices`, running the real middleware order: unauthenticated requests get 401, wrong-policy requests get 403, CORS preflight from an unlisted origin is refused.
- An endpoint inventory test (from `EndpointDataSource`) asserting every endpoint has authorisation metadata or an explicit `AllowAnonymous`.
- A host built with `ValidateScopes = true` and `ValidateOnBuild = true` in CI, and startup tests with production-like configuration so `ValidateOnStart` failures surface before deploy.
- Behind the real proxy in staging: log `Request.Scheme`, `Host` and `Connection.RemoteIpAddress` and compare with the client; send a spoofed `X-Forwarded-For` and confirm it is not trusted.
- Two instances behind a load balancer: log in on one, continue on the other, then redeploy and confirm the session and antiforgery tokens still validate.
- Load test at target concurrency with `dotnet-counters` (thread-pool queue length, GC heap, requests per second) and p99 latency; compare OpenAPI output against the committed contract.

## 11. Version notes

| Item | Version context | Source |
|---|---|---|
| Support policy | .NET 11 STS (11.0.1) and .NET 10 LTS (10.0.16) supported to 2028-11-14; .NET 8 and 9 ended 2026-11-10; LTS three years, STS two years; last six months security-only; page updated 2026-12-08 | https://dotnet.microsoft.com/en-us/platform/support/policy/dotnet-core (registry id `dotnet-support-policy`) |
| Minimal APIs recommended | Microsoft recommends Minimal APIs and lists controller-only features (model binder extensibility, `IModelValidator`, application parts, OData); page updated 2026-12-16 | https://learn.microsoft.com/en-us/aspnet/core/fundamentals/apis |
| .NET 10 changes | Minimal API validation (`AddValidation`), OpenAPI 3.1, cookie auth returns 401/403 for known API endpoints | https://learn.microsoft.com/en-us/aspnet/core/release-notes/aspnetcore-10.0 |
| .NET 11 changes | OpenAPI 3.2 default, async validation, endpoint filters see binding failures, `[ShortCircuit]`, native OpenTelemetry HTTP server attributes, Zstandard compression | https://learn.microsoft.com/en-us/aspnet/core/release-notes/aspnetcore-11 |
| Middleware order and automatic middleware | Order rules; `WebApplication` auto-adds routing, authentication and authorisation | https://learn.microsoft.com/en-us/aspnet/core/fundamentals/middleware/ , https://learn.microsoft.com/en-us/aspnet/core/fundamentals/minimal-apis/webapplication |
| DI and scope validation | Captive dependencies; `ValidateScopes` set only in Development by the default builder | https://learn.microsoft.com/en-us/aspnet/core/fundamentals/dependency-injection , https://learn.microsoft.com/en-us/dotnet/core/extensions/dependency-injection , https://learn.microsoft.com/en-us/aspnet/core/fundamentals/host/web-host |
| Hosting and proxies | In-process IIS default since 3.0; forwarded headers defaults (none forwarded, loopback only, `ForwardLimit` 1) | https://learn.microsoft.com/en-us/aspnet/core/host-and-deploy/iis/in-process-hosting , https://learn.microsoft.com/en-us/aspnet/core/host-and-deploy/proxy-load-balancer |
| Native AOT | Supported app types and feature compatibility table; MVC not compatible | https://learn.microsoft.com/en-us/aspnet/core/fundamentals/native-aot |
| Secrets, authorisation, Data Protection, HttpClient | Secret Manager is unencrypted and development-only; fallback policy; multi-machine key ring; `PooledConnectionLifetime` | https://learn.microsoft.com/en-us/aspnet/core/security/app-secrets , https://learn.microsoft.com/en-us/aspnet/core/security/authorization/secure-data , https://learn.microsoft.com/en-us/aspnet/core/security/data-protection/configuration/overview , https://learn.microsoft.com/en-us/dotnet/fundamentals/networking/http/httpclient-guidelines |

## 12. Limitations

- Blazor, SignalR, gRPC and Entity Framework Core are covered only where they meet hosting, DI or auth; each has its own documentation and pitfalls.
- Identity provider configuration (Entra ID, Auth0, Keycloak) and token design belong to `identity-access-management`.
- Cloud-specific hosting (App Service, Container Apps, AKS) adds its own proxy, scaling and secret behaviour; see `azure-engineering` and `kubernetes-engineering`.
- Default values quoted here are for .NET 10 and 11; older or newer releases may differ.
