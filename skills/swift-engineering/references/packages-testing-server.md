# Swift packages, testing, profiling and server-side Swift

Use this reference for Swift Package Manager manifests and resolution, lint and format setup, Swift Testing and XCTest patterns, memory and copy-on-write profiling, and server-side Swift with SwiftNIO and Vapor. Release-dependent details were checked against swift.org release announcements; re-check them against the installed toolchain.

## Swift Package Manager

- `// swift-tools-version: X.Y` on the first line sets the manifest API and, from 6.0, the default language mode for all targets.
- `Package.resolved` records exact resolved versions and revisions. Commit it for apps, executables and services. For libraries, consumers resolve their own graph; committing it still helps reproducible CI for the library itself.
- Requirement forms: `from: "1.4.0"` (up to next major), `.upToNextMinor(from:)`, `exact:` (avoid for libraries, it blocks consumers), `branch:`/`revision:` (development only; not allowed in a published library's dependency graph for version-based resolution).
- Useful commands: `swift package resolve`, `swift package update <name>`, `swift package show-dependencies --format json`, `swift package describe`, `swift build --build-tests`.
- Swift 6.2 added `treatAllWarnings(as:)` and `treatWarning(_:as:)` target settings for warning control.
- Swift 6.4 made Swift Build the default build system for SwiftPM and added SBOM generation (SPDX and CycloneDX). Validate CI output and build scripts when upgrading; build-system changes can alter artefact paths and plugin behaviour.
- Build plugins and macros execute code at build time; review them as dependencies with build-time privileges (see `software-supply-chain-security`).

## Formatting and linting

| Tool | Role | Notes |
|---|---|---|
| swift-format | Formatter and basic linter | Bundled with Swift 6 toolchains (`swift format`, `swift format lint --strict`); configured by `.swift-format` JSON. |
| SwiftFormat (Nick Lockwood) | Alternative formatter | Third-party; do not run both formatters on one codebase. |
| SwiftLint | Style and correctness rules | Third-party; `.swiftlint.yml`; run `--strict` in CI; custom rules for project conventions. |

Keep one formatter; record the tool version in CI. Suppressions (`// swiftlint:disable:next rule`) carry a reason.

## Swift Testing

Swift Testing ships with Swift 6 toolchains and Xcode 16 or later.

```swift
import Testing
@testable import OrdersCore

@Suite("Order parsing")
struct OrderParsingTests {
    @Test(arguments: ["", " ", "12-ab"])
    func rejectsInvalidIDs(_ raw: String) {
        #expect(throws: OrderID.ParseError.self) { try OrderID(parsing: raw) }
    }

    @Test func parsesCanonicalID() throws {
        let id = try #require(try? OrderID(parsing: "ORD-42"))   // stops the test if nil
        #expect(id.number == 42)
    }
}

@Test func cacheCoalescesConcurrentLoads() async throws {
    let counter = LoadCounter()   // actor
    let cache = ThumbnailCache()
    let url = try #require(URL(string: "https://example.test/a.png"))
    async let a = cache.data(for: url) { _ in await counter.increment(); return Data([1]) }
    async let b = cache.data(for: url) { _ in await counter.increment(); return Data([1]) }
    _ = try await (a, b)
    #expect(await counter.value == 1)
}
```
- Tests run in parallel by default; tests sharing mutable global state must be serialised (`.serialized` trait) or, better, stop sharing state.
- Traits: `.disabled("reason")`, `.bug(...)`, `.timeLimit(.minutes(1))`, `.tags(...)`, `.enabled(if:)`.
- Swift 6.4 lets `XCTAssert` functions work inside Swift Testing and `#expect` inside XCTest, easing incremental migration.

## XCTest

Still required for UI tests (`XCUIApplication`) and for performance tests with `measure`. Async test methods (`func testX() async throws`) are supported; use `XCTestExpectation` with `fulfillment(of:timeout:)` only for callback APIs. Never use fixed sleeps to wait for asynchronous work.

## Property-based and snapshot testing

Use third-party libraries only where they pay for themselves: property-based testing for parsers and encoders (see `testing-engineering` and the property-test rule in [engineering rules](../../../principles/engineering-rules.json)), snapshot tests for view rendering with a documented re-record procedure.

## Memory and copy-on-write profiling

ARC traffic and copy-on-write copies are the Swift-specific performance costs most often misread.

```swift
// Copy-on-write in a custom type: share storage until mutation.
struct Matrix {
    private final class Storage { var values: [Double]; init(_ v: [Double]) { values = v } }
    private var storage: Storage

    init(count: Int) { storage = Storage(Array(repeating: 0, count: count)) }

    subscript(i: Int) -> Double {
        get { storage.values[i] }
        set {
            if !isKnownUniquelyReferenced(&storage) { storage = Storage(storage.values) }
            storage.values[i] = newValue
        }
    }
}
```
Procedure:
1. Build in release configuration; debug builds distort ARC and inlining costs.
2. Time Profiler: look for `swift_retain`/`swift_release`, `swift_beginAccess` (exclusivity checks) and array copy functions in hot frames.
3. Allocations with generation marks: repeat an action N times; persistent growth per generation indicates a leak or an unbounded cache.
4. Leaks and the Xcode memory graph debugger: confirm cycles, then fix with `weak` captures or ownership changes.
5. Fixes in order: avoid needless reference types in hot paths, mark classes `final`, reserve capacity, mutate in place through `inout`, avoid holding a second reference to a buffer while mutating it.

On Linux, use `perf`, `valgrind --tool=massif` or `heaptrack` for the same questions; Instruments is Apple-only.

## Server-side Swift

**SwiftNIO** provides event loops, channels and non-blocking I/O. Core rules:
- Never block an event loop thread (file I/O, locks held for long, synchronous network calls, heavy CPU). Use `NIOThreadPool`, `NIOFileSystem` or async APIs.
- Each channel is bound to one event loop; state touched only from that loop needs no lock. Crossing loops requires hopping (`eventLoop.execute`, `hop(to:)`).
- Backpressure: respect channel writability and bound inbound buffers; do not read unbounded request bodies into memory.

**Vapor** is a web framework built on SwiftNIO with async/await route handlers, Fluent ORM and middleware. Check the current major version and its migration notes in the Vapor documentation before upgrading; this skill does not pin a Vapor version.

```swift
// Vapor-style route: validate, bound, and keep handlers non-blocking.
app.on(.POST, "orders", body: .collect(maxSize: "64kb")) { req async throws -> OrderDTO in
    try CreateOrder.validate(content: req)            // Validatable input, checked before decoding
    let input = try req.content.decode(CreateOrder.self)
    return try await req.application.orders.create(input, on: req.db)
}
```
Service concerns (timeouts, graceful shutdown, health, idempotency) follow `backend-engineering`. For graceful shutdown, use the framework's lifecycle hooks or `swift-service-lifecycle` so in-flight requests drain on SIGTERM.

Linux builds: pin the toolchain image in CI, build release binaries with `swift build -c release`; the fully static Linux SDK (Swift 6+) produces binaries without a Foundation runtime dependency on the host. Foundation on Linux (swift-corelibs-foundation, being replaced by swift-foundation) can differ in behaviour from Apple platforms; test on Linux in CI.

## Toolchain upgrades

1. Read the release announcement for every version between current and target.
2. Upgrade CI and local toolchains together; record `swift --version` in build logs.
3. Build with warnings visible; new diagnostics often come from stricter checking rather than regressions.
4. Run the full test suite on every supported platform, plus Thread Sanitizer for concurrency-heavy code.
5. Regenerate `Package.resolved` only when dependency updates are intended, and review the diff.
