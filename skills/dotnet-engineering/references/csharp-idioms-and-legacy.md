# C# idioms and legacy projects

Review idioms for modern C#, EF Core query pitfalls, XML documentation comments, and working in .NET Framework projects that do not use the SDK project format. Examples target .NET 10 or 11 (C# 14 or 15) unless marked as .NET Framework, and compile with nullable reference types enabled and warnings as errors.

## 1. Naming

| Element | Convention | Example |
|---|---|---|
| Types, namespaces, public members, methods, properties, events | PascalCase | `OrderService`, `PlaceAsync` |
| Interfaces | `I` plus PascalCase | `IOrderRepository` |
| Parameters, locals | camelCase | `orderId` |
| Private and internal instance fields | `_camelCase` | `_repository` |
| Constants (fields and locals) | PascalCase | `MaxRetries` |
| Async methods returning awaitables | `Async` suffix | `SaveAsync` |
| Attribute types | `Attribute` suffix | `AuditedAttribute` |
| Non-flag enums, flag enums | Singular, plural | `OrderStatus`, `FilePermissions` |

- Prefer clear names over abbreviations; encode units in names when the type does not (`timeoutSeconds`, or better a `TimeSpan`).
- Enforce conventions with `.editorconfig` naming rules and `dotnet format` in CI rather than review comments.
- Write identifiers, comments and user-facing defaults in one agreed language; keep localisable text in resources, not duplicated per locale in code.

## 2. Nullable reference types

- **Should:** Enable `<Nullable>enable</Nullable>` for every project (recent templates do). For a large legacy codebase, enable it per file with `#nullable enable` or use `warnings` mode first, then fix warnings directory by directory.
- Treat nullable warnings as errors in CI once a project is clean (`<WarningsAsErrors>nullable</WarningsAsErrors>`).
- Validate at entry points: public API parameters, controller and handler inputs, deserialised payloads, configuration and interop results. Inside the boundary rely on the annotations.
- Use the null-forgiving operator `!` only where you can state why the value cannot be null; prefer fixing the annotation or adding `[NotNullWhen]`, `[MemberNotNull]` and similar attributes.
- Remember annotations are compile-time only: deserialisers and reflection can still produce nulls in non-nullable properties, so validate those objects.

```csharp
public sealed class OrderService(IOrderRepository repository, TimeProvider clock)
{
    public async Task<Order> PlaceAsync(PlaceOrder command, CancellationToken ct)
    {
        ArgumentNullException.ThrowIfNull(command);
        ArgumentException.ThrowIfNullOrWhiteSpace(command.CustomerId);
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(command.Quantity);

        var order = Order.Create(command.CustomerId, command.Quantity, clock.GetUtcNow());
        await repository.AddAsync(order, ct);
        return order;
    }
}
```

## 3. Disposal

- Use `using` declarations or statements for every `IDisposable` and `await using` for `IAsyncDisposable` you create and own.
- Do not dispose objects you do not own, for example services resolved from dependency injection; the container disposes them.
- Do not create and dispose `HttpClient` per request; use `IHttpClientFactory` or a long-lived client with `PooledConnectionLifetime`.
- Implement `IDisposable` only when the type owns disposable fields or unmanaged resources; seal the class or use the standard dispose pattern when inheritance is possible. Finalisers are for unmanaged handles only; prefer `SafeHandle`.
- Analysers CA2000 (dispose before losing scope) and CA1816 help; enable them in review builds.

## 4. EF Core query and tracking pitfalls

| Pitfall | Symptom | Fix |
|---|---|---|
| Tracking read-only queries | Memory and CPU cost for snapshotting entities never updated | `AsNoTracking()` for read-only queries, or set `QueryTrackingBehavior.NoTracking` on a read-only context |
| No-tracking query with repeated related entities | Duplicate instances for the same row | `AsNoTrackingWithIdentityResolution()` |
| Lazy loading in a loop (N+1) | One query per parent row | Eager `Include` (with filtered include where needed) or a projection |
| Loading whole entities for a list view | Wide `SELECT` and large graphs | Project with `Select` into a DTO with only the needed columns |
| Cartesian explosion from several collection includes | Very large result sets | `AsSplitQuery()` or separate queries; measure both |
| Unbounded queries | Memory spikes, timeouts | Always page (`Skip`/`Take` with a stable order, or keyset paging) |
| Long-lived or shared `DbContext` | Growing change tracker, thread-safety exceptions | One context per unit of work (scoped per request); never share across threads |
| Updating entities bound directly from requests | Overposting, unintended column updates | Load the entity, copy allowed fields from an input model, then save |
| Sync calls in async code | Thread-pool starvation | `ToListAsync`, `SaveChangesAsync`, passing the cancellation token |
| Raw SQL with string interpolation into `FromSqlRaw` | SQL injection | `FromSql`/`FromSqlInterpolated` (parameterised) or LINQ |

Inspect generated SQL (`ToQueryString()` or logging) and query plans for hot paths before and after changes.

## 5. XML documentation comments

- Enable `<GenerateDocumentationFile>true</GenerateDocumentationFile>` for libraries and public APIs; the compiler then warns (CS1591) for undocumented public members. Treat the warning as an error for published packages, and suppress it only for generated or internal-only assemblies.
- For each public member document: `<summary>`; every `<param>` and `<typeparam>`; `<returns>` for non-void members (describe what the task result is for async methods); each `<exception cref="...">` the caller can reasonably handle, with the condition; `<value>` for properties where useful; and `<remarks>` for thread-safety, side effects and performance notes.
- Use `cref` for references so the compiler checks they exist; use `<paramref>` and `<see langword="null"/>` rather than plain text.
- Use `<inheritdoc/>` on overrides and interface implementations whose contract is unchanged; use `<inheritdoc cref="..."/>` to reuse text from another member. Write a new comment when the implementation narrows or adds behaviour (extra exceptions, different performance).
- Document deprecation with `[Obsolete("Use X instead.", DiagnosticId = "...")]` plus a `<remarks>` note naming the replacement and removal version.

```csharp
/// <summary>Reserves stock for an order line.</summary>
/// <param name="sku">Stock-keeping unit to reserve.</param>
/// <param name="quantity">Units to reserve; must be positive.</param>
/// <param name="ct">Cancels the reservation request.</param>
/// <returns>The reservation, or <see langword="null"/> when stock is insufficient.</returns>
/// <exception cref="ArgumentOutOfRangeException"><paramref name="quantity"/> is zero or negative.</exception>
Task<Reservation?> ReserveAsync(string sku, int quantity, CancellationToken ct);
```

The same rules apply in other languages: document parameters, return value, errors raised and deprecation on the public contract, and reuse inherited documentation rather than copying it. See the Java and Python skills for their equivalents.

## 6. .NET Framework and non-SDK projects

### Detecting the project style

- SDK-style: the root element is `<Project Sdk="Microsoft.NET.Sdk">` (or `.Web`, `.WindowsDesktop`, `.Razor`). Source files are included by default globs.
- Non-SDK (legacy): the root element has `ToolsVersion` and an `xmlns` of the MSBuild 2003 schema, imports `Microsoft.CSharp.targets`, and lists every source file as `<Compile Include="..."/>`.

### Working rules for non-SDK projects

- **Should:** Add every new source file as an explicit `<Compile Include="Folder\File.cs" />` item (and resources as `EmbeddedResource`, content as `Content` or `None`). A file that exists on disk but is missing from the project is silently not compiled.
- Do not add `Compile` items that duplicate default globs in SDK-style projects; that causes a duplicate-items build error.
- Build with MSBuild from a Visual Studio or Build Tools installation (`msbuild Solution.sln -restore -p:Configuration=Release`); `dotnet build` does not support every legacy project type (for example some web application and designer-heavy projects).
- Language version: .NET Framework projects default to C# 7.3. Features that need runtime support (default interface members, some `Span`-based patterns, `init` without polyfills, nullable attributes without polyfills) are not available there. Microsoft warns that choosing a language version newer than the framework default can cause hard-to-diagnose compile-time and runtime errors; if a team chooses it for syntax-only features, pin a specific version (never `latest`) and document the decision.
- Check the target framework version (`TargetFrameworkVersion`) before using APIs; prefer 4.8 or 4.8.1 for supported systems.

### packages.config versus PackageReference

| Aspect | packages.config | PackageReference |
|---|---|---|
| Where dependencies are listed | Separate `packages.config` with every transitive package | In the project file; transitive packages resolved at restore |
| Restore | `nuget restore` to a `packages` folder, with `HintPath` references | `msbuild -restore` or `dotnet restore` to the global package folder |
| Install scripts and content | Runs `install.ps1`; copies `content` files into the project | Does not run install scripts; `content` folders not copied (use `contentFiles`) |
| Version constraints | Supports `allowedVersions` | No upgrade constraints; supports floating versions and central package management |

- Migrate with the Visual Studio migrator where available (not for ASP.NET web application projects or C++), then review packages the migrator flags for install-script or content-file dependencies, build, run tests and compare output folders.
- Do not mix the two formats in one project.

### Moving to modern .NET

- Inventory APIs not available on modern .NET (Web Forms, WCF server, Windows Workflow, AppDomains, remoting, `BinaryFormatter`) and pick replacements before converting.
- Convert project files to SDK style first (the project still targets .NET Framework), then multi-target or retarget library by library from the leaves of the dependency graph, with tests at each step.
