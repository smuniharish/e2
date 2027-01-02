# ASP.NET Core app models

Choosing a UI or endpoint model, Razor Pages conventions, and upgrade steps. Minimal APIs versus controllers, hosting, middleware, authentication and performance are covered in [ASP.NET Core](aspnet-core.md). Freshness: .NET 10 is LTS and .NET 11 is STS; check the .NET support policy and the current migration guide before upgrading.

## 1. Decision paths

| Need | Choose | Notes |
|---|---|---|
| New interactive web UI, component reuse, C# on client and server | Blazor (Blazor Web App) | Microsoft's recommendation for most new web UI. Pick render modes per component: static server rendering by default, interactive server (needs a persistent connection and server memory per circuit) or WebAssembly (download size, no server secrets on the client) only where interaction needs it |
| Server-rendered, form-centric pages (CRUD, admin, content) | Razor Pages | Page-focused: each page has a `PageModel` with handlers; simpler than MVC for page-by-page flows |
| Large server-rendered app with shared controllers, filters and views, or an existing MVC codebase | MVC | Keep for existing apps; new page-centric work can use Razor Pages in the same app |
| HTTP APIs for other services, SPAs or mobile apps | Minimal APIs (or controllers where their conventions and filters are already established) | See [ASP.NET Core](aspnet-core.md#5-minimal-apis-versus-controllers) |
| Server push and real-time updates to browsers (dashboards, chat, notifications) | SignalR | Uses WebSockets, falling back to server-sent events then long polling. Scale-out needs a backplane (for example Redis or Azure SignalR Service) and sticky sessions unless WebSockets only |
| High-throughput service-to-service RPC with a contract-first schema and streaming | gRPC | HTTP/2 and Protocol Buffers. Browsers need gRPC-Web (with limits on streaming) or JSON transcoding; not a default for public browser APIs |
| Existing JavaScript front end (React, Angular, Vue) | API plus the SPA's own toolchain | Host separately or serve static output; keep auth as cookie plus antiforgery for same-site, or tokens via a backend-for-frontend |

Record the choice and the rejected options in an architecture decision record. Mixing models in one app is supported (for example Razor Pages for admin plus Minimal APIs plus a SignalR hub).

## 2. Razor Pages conventions

### Bind to input models, not entities

- **Should:** Bind posted forms to a dedicated input model that contains only fields the user may set, with validation attributes. Never put `[BindProperty]` on an EF Core entity or domain object: model binding sets any posted property (overposting), including keys, roles, prices or audit fields.
- On edit, load the entity by key, check authorisation for that resource, copy allowed fields from the input model (manually, with a mapping function, or `TryUpdateModelAsync` with an explicit property list), then save.
- Use `[BindProperty(SupportsGet = true)]` only for query or route values needed on GET, such as filters and page numbers.

```csharp
public sealed class EditModel(AppDbContext db) : PageModel
{
    [BindProperty] public ProductInput Input { get; set; } = new();

    public sealed class ProductInput
    {
        [Required, StringLength(100)] public string Name { get; set; } = "";
        [Range(0, 1_000_000)] public decimal Price { get; set; }
    }

    public async Task<IActionResult> OnGetAsync(int id, CancellationToken ct)
    {
        var product = await db.Products.AsNoTracking().SingleOrDefaultAsync(p => p.Id == id, ct);
        if (product is null) return NotFound();
        Input = new ProductInput { Name = product.Name, Price = product.Price };
        return Page();
    }

    public async Task<IActionResult> OnPostAsync(int id, CancellationToken ct)
    {
        if (!ModelState.IsValid) return Page();
        var product = await db.Products.SingleOrDefaultAsync(p => p.Id == id, ct);
        if (product is null) return NotFound();
        product.Name = Input.Name;
        product.Price = Input.Price;
        await db.SaveChangesAsync(ct);
        TempData["Status"] = "Saved";
        return RedirectToPage("./Index");
    }
}
```

### Post-redirect-get

- After a successful POST that changes state, return `RedirectToPage` (post-redirect-get) so refresh and back do not resubmit. Carry one-off messages in `TempData`.
- On validation failure, return `Page()` to redisplay the form with errors; do not redirect.

### Handlers

- Handler methods are named `On{Verb}[Name][Async]`: `OnGet`, `OnPostAsync`, `OnPostDeleteAsync`. Named handlers are selected with `asp-page-handler="Delete"` on the form or button (the handler name is the text between the verb and `Async`).
- Keep handlers thin: validate, call an application service, redirect. Return `NotFound()` or `Forbid()` rather than throwing for expected cases.
- Use POST (not GET) for every state change, including delete links.

### Antiforgery

- Forms rendered with the form tag helper in Razor Pages, MVC views and Blazor SSR include an antiforgery token and the endpoints validate it. Do not disable it with `[IgnoreAntiforgeryToken]` for browser-submitted forms.
- From .NET 11, `WebApplication.CreateBuilder` also adds automatic CSRF protection middleware that checks `Sec-Fetch-Site` and `Origin` headers. It complements, not replaces, token validation: keep `app.UseAntiforgery()` where endpoints rely on tokens, especially if the automatic middleware is disabled or the host is not built with `WebApplication`.
- For cross-origin form posts that are intended, configure the allowed origins explicitly rather than turning protection off.
- For JavaScript requests using cookie authentication, send the token in a header and validate it.

### Review check: direct entity binding

Flag in review or with a scripted check:

- `[BindProperty]`, `[FromForm]` or handler parameters whose type is an EF Core entity (a type exposed as `DbSet<T>`) or a domain aggregate.
- `_context.Attach(entity).State = EntityState.Modified` or `Update(entity)` on an object that came from model binding.
- `TryUpdateModelAsync` without an explicit list of allowed properties.

A simple automated check: collect the entity types from `DbSet<T>` properties, then search `PageModel` and controller classes for bound properties or parameters of those types, and fail the build or review when found.

## 3. Upgrades

1. Read the official migration guide for the target version (for example "Migrate from ASP.NET Core in .NET 10 to .NET 11") and the breaking-change list for ASP.NET Core, EF Core and the runtime.
2. Update `global.json` to the new SDK, the `TargetFramework` (for example `net10.0` to `net11.0`), and every `Microsoft.AspNetCore.*`, `Microsoft.EntityFrameworkCore.*` and `Microsoft.Extensions.*` package to the matching version.
3. Rebuild with warnings as errors, fix obsoletions (for example Razor runtime compilation is obsolete from .NET 10; use the Razor source generator and hot reload), then run unit, integration and end-to-end tests.
4. Check behaviour changes explicitly: new default middleware (such as the .NET 11 automatic CSRF protection), authentication defaults, JSON serialisation defaults and container base image changes.
5. Deploy to a staging environment and compare error rates and latency before production.

Move from an STS release to the next LTS or STS before the STS end of support; both .NET 10 and 11 currently end support on the same date, so plan the move to the next LTS early.
