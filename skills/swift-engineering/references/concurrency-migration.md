# Swift concurrency and Swift 6 migration

Use this reference when enabling complete concurrency checking, moving a target to the Swift 6 language mode, or fixing data-race diagnostics in Swift code. Versions and flags were checked against the Swift 6 concurrency migration guide and Swift release announcements; re-check them for the exact toolchain in use.

## Versions and switches

| Toolchain | What changes |
|---|---|
| Swift 5.10 | Complete data-race checking available as warnings (`-strict-concurrency=complete`). |
| Swift 6.0 | Swift 6 language mode makes data-race diagnostics errors; typed throws; Synchronization library (`Mutex`, `Atomic`); swift-format bundled. |
| Swift 6.2 | Approachable concurrency: main-actor default isolation option, `NonisolatedNonsendingByDefault` upcoming feature, `@concurrent`; `InlineArray`, `Span`, opt-in strict memory safety; SwiftPM warning control. |
| Swift 6.4 | `withTaskCancellationShield`, async calls in `defer`, Swift Build as the SwiftPM default build system, SBOM generation. |

How to turn checking on:

| Build system | Warnings only (Swift 5 mode) | Swift 6 mode |
|---|---|---|
| SwiftPM 6.x tools | `.enableUpcomingFeature("StrictConcurrency")` in the target's `swiftSettings` | `// swift-tools-version: 6.0` (all targets), opt out per target with `.swiftLanguageMode(.v5)` |
| SwiftPM 5.9/5.10 tools | `.enableExperimentalFeature("StrictConcurrency")` | not available |
| Xcode | Strict Concurrency Checking = Complete (`SWIFT_STRICT_CONCURRENCY = complete`) | Swift Language Version = 6 (`SWIFT_VERSION = 6`) |
| Command line | `swift build -Xswiftc -strict-concurrency=complete` | `-swift-version 6` |

Upcoming features can be adopted one at a time with `.enableUpcomingFeature("Name")` or `-enable-upcoming-feature Name`. Recent SwiftPM releases provide `swift package migrate --to-feature <Name>` to apply fix-its for a feature such as `NonisolatedNonsendingByDefault`; check availability in the installed toolchain.

## Migration procedure

1. Pick the module with fewest dependents first if it is a leaf library, or the module that owns shared state if races are already suspected.
2. Update dependencies to versions that have adopted Sendable annotations; many warnings disappear.
3. Enable complete checking as warnings, build, and record the diagnostic count by category.
4. Fix root causes in this order: global and static mutable state, types that should be Sendable, isolation of UI code, closures crossing isolation, completion-handler bridges.
5. When warnings reach zero, switch that target to the Swift 6 language mode and keep it there; do not toggle back.
6. Repeat per module. Mixed modes across targets are supported; a Swift 6 module can depend on a Swift 5 module.
7. Record every remaining escape hatch with a reason and an owner.

For app targets on Swift 6.2 or later, consider main-actor default isolation: most UI code is then isolated without annotations, and only deliberately concurrent code opts out with `nonisolated` or `@concurrent`. Evaluate this per module; it changes the meaning of unannotated declarations.

## Diagnostic to fix table

| Diagnostic (abbreviated) | Root cause | Preferred fix |
|---|---|---|
| global variable is not concurrency-safe because it is non-isolated global shared mutable state | mutable `var` global or `static var` | make it `let`; isolate it to `@MainActor`; move it into an actor; last resort `nonisolated(unsafe)` with external locking |
| capture of non-sendable type in a `@Sendable` closure | class instance captured by a closure that runs elsewhere | make the type Sendable, copy the needed values into the closure, or keep the work on one actor |
| sending 'x' risks causing data races | value still used after being handed to another domain | stop using it after the transfer, or make it Sendable |
| call to main actor-isolated method in a synchronous nonisolated context | UI code called from background code | make the caller `@MainActor` or `await MainActor.run { }` from async code |
| main actor-isolated property cannot be used to satisfy nonisolated protocol requirement | protocol conformance crosses isolation | isolated conformance where the toolchain supports it, `nonisolated` members over immutable state, or an actor-isolated protocol |
| stored property of Sendable-conforming class is mutable | `final class` with `var` marked `Sendable` | make stored properties `let`, protect state with `Mutex`, or use an actor |

Dynamic isolation fallbacks, for code the compiler cannot see through (for example, Objective-C callbacks documented to arrive on the main thread):

```swift
func legacyCallbackOnMainThread() {
    MainActor.assumeIsolated {   // traps at runtime if not actually on the main actor
        model.refresh()
    }
}
```
`assumeIsolated` is a runtime check, not a fix; keep it at the edge where the guarantee is documented.

## Sendable patterns

```swift
// Value type: Sendable inferred for non-public types, declare it for public ones.
public struct Quote: Sendable, Hashable {
    public let symbol: String
    public let price: Decimal
}

// Synchronously accessed shared state with a lock (Synchronization library, Swift 6;
// check platform availability, for example macOS 15 / iOS 18).
import Synchronization

final class RequestCounter: Sendable {
    private let count = Mutex(0)
    func increment() -> Int { count.withLock { $0 += 1; return $0 } }
}

// Legacy type with its own locking: documented escape hatch.
// Safety: all mutable state is guarded by `lock`; reviewed 2027-01.
final class LegacyStore: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [String: Data] = [:]
    func value(_ key: String) -> Data? { lock.withLock { items[key] } }
}
```

## Actors and reentrancy

Actor methods run one at a time, but every `await` inside an actor is a suspension point where other calls may run. After an `await`, re-read state rather than relying on values read before it. Coalesce duplicate work by storing in-flight `Task`s, as in the `ThumbnailCache` example in SKILL.md. Avoid long synchronous work inside actors: it blocks every caller of that actor.

Global actors (`@MainActor` or a custom `@globalActor`) isolate many types to one executor. Use a custom global actor only when several types must share one serial domain; otherwise prefer plain actors.

## Bridging callbacks with continuations

```swift
func fetchProfile(id: String) async throws -> Profile {
    try await withCheckedThrowingContinuation { continuation in
        legacyClient.fetchProfile(id: id) { result in
            switch result {            // every path resumes exactly once
            case .success(let profile): continuation.resume(returning: profile)
            case .failure(let error): continuation.resume(throwing: error)
            }
        }
    }
}
```
Checked continuations report resuming twice (a crash) and never resuming (a runtime warning when the continuation is destroyed). Use the unsafe variants only after profiling shows the check matters. If the legacy API supports cancellation, wire it with `withTaskCancellationHandler`.

## Bounded task groups

Adding thousands of child tasks at once creates memory pressure and contention. Seed a fixed number and add one per completion:

```swift
func downloadAll(_ urls: [URL], limit: Int = 8) async throws -> [URL: Data] {
    try await withThrowingTaskGroup(of: (URL, Data).self) { group in
        var results: [URL: Data] = [:]
        var iterator = urls.makeIterator()
        for _ in 0..<limit {
            guard let url = iterator.next() else { break }
            group.addTask { (url, try await fetch(url)) }
        }
        while let (url, data) = try await group.next() {
            results[url] = data
            if let next = iterator.next() {
                group.addTask { (next, try await fetch(next)) }
            }
        }
        return results
    }
}
```
A thrown error cancels the remaining children when the group scope exits; children must check cancellation to stop promptly.

## Cancellation

- Cancellation is cooperative. Long loops call `try Task.checkCancellation()` or check `Task.isCancelled`.
- `Task.sleep` and most async system APIs throw `CancellationError` when cancelled; do not swallow it silently in library code.
- Unstructured tasks are not cancelled when their creator is deallocated; store the handle and cancel it.
- Cleanup that must run to completion after cancellation (closing a file, sending a final message) can use `withTaskCancellationShield` on Swift 6.4+.

## Where work runs

Under the Swift 6.2 `NonisolatedNonsendingByDefault` feature, a non-isolated `async` function runs on the caller's actor instead of hopping to the global concurrent executor. This reduces Sendable friction but means CPU-heavy async code called from the main actor runs on the main actor. Mark such functions `@concurrent` so they run in the concurrent pool. Without the feature, non-isolated async functions already leave the caller's actor. Test UI responsiveness after enabling the feature.

## Detecting races and hangs

- **Thread Sanitizer**: `swift test --sanitize=thread`, or enable it in the Xcode scheme. It finds races only on executed paths and slows execution significantly; run on a schedule and for concurrency changes.
- **Swift Concurrency instrument** (Instruments): shows task lifetimes, actor queues and hops; use it to find actors that serialise too much work or tasks that never finish.
- **Main Thread Checker and Hangs instrument**: find UI updates off the main thread and main-thread blocking on Apple platforms.
- Compiler checking covers Swift; Objective-C and C called through unannotated APIs are outside it. Treat such boundaries as unchecked and wrap them in an actor or documented lock.
