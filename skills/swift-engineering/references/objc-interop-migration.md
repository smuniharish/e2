# Objective-C interoperability and migration

Use this reference for mixed Swift and Objective-C targets, for annotating Objective-C APIs so they import well into Swift, and for migrating Objective-C code to Swift. Objective-C work in this repository is routed through `swift-engineering`; platform concerns stay with `mobile-engineering`. Details were checked against Apple's "Importing Objective-C into Swift", "Migrating your Objective-C code to Swift" and "Designating nullability in Objective-C APIs" documentation.

## How the two languages see each other

| Direction | Mechanism | Notes |
|---|---|---|
| Objective-C into Swift, same app target | Bridging header (`<Product>-Bridging-Header.h`), set in the "Objective-C Bridging Header" build setting | Import only headers Swift needs; every header imported here is compiled for all Swift files in the target. |
| Objective-C into Swift, framework target | Umbrella header and module map | Bridging headers are not supported for framework targets; make headers public or project headers in the module. |
| Swift into Objective-C, same target | Generated header `<Module>-Swift.h`, imported in `.m` files | Contains `@objc`-compatible `public` and `open` declarations, plus `internal` ones in app targets with a bridging header. `private` and `fileprivate` never appear. |
| Swift into Objective-C headers | `@class MySwiftType;` forward declaration | Do not import `-Swift.h` in a `.h` file; it causes cycles. |

A Swift declaration is visible to Objective-C only if its type can be represented there: classes inheriting from `NSObject`, `@objc` protocols, `@objc` enums with integer raw values, and members whose parameter and return types are bridgeable. Structs, generic types, enums with associated values, tuples and Swift-only protocols are invisible.

## Annotating Objective-C for Swift

Nullability decides whether an Objective-C pointer imports as an optional.

| Objective-C annotation | Swift import |
|---|---|
| `nonnull` / `_Nonnull` | non-optional `T` |
| `nullable` / `_Nullable` | `T?` |
| `null_resettable` (properties) | getter `T`, setter accepts `nil` |
| none | implicitly unwrapped `T!` (crashes on `nil` when used as non-optional) |

```objc
// OrderStore.h
NS_ASSUME_NONNULL_BEGIN

typedef NS_ENUM(NSInteger, OrderState) {
    OrderStatePending,
    OrderStateShipped,
};

typedef NSString *OrderID NS_TYPED_EXTENSIBLE_ENUM;   // imports as a RawRepresentable struct

@interface OrderStore : NSObject
@property (nonatomic, readonly, copy) NSArray<NSString *> *orderIDs;   // [String]
- (nullable NSDictionary<NSString *, id> *)orderWithID:(NSString *)orderID;
- (BOOL)saveOrder:(NSDictionary *)order error:(NSError **)error;        // throws in Swift
- (void)fetchOrdersWithCompletion:(void (^)(NSArray<NSString *> *_Nullable ids,
                                            NSError *_Nullable error))completion
    NS_SWIFT_NAME(fetchOrders(completion:));
@end

NS_ASSUME_NONNULL_END
```

Import effects to rely on:
- `NS_ASSUME_NONNULL_BEGIN`/`END` marks every unannotated pointer in the region `nonnull`; mark exceptions `nullable`. Annotate whole headers; partial annotation produces compiler warnings.
- Lightweight generics (`NSArray<NSString *>`) import as typed Swift collections instead of `[Any]`.
- `NS_ENUM` imports as a Swift enum; `NS_OPTIONS` as an `OptionSet`; `NS_SWIFT_NAME` renames; `NS_REFINED_FOR_SWIFT` hides an API behind a `__` prefix so a Swift extension can wrap it.
- Methods with a trailing `NSError **` parameter and `BOOL` or nullable return import as `throws`.
- Completion-handler methods can be imported as `async` functions as well as callback forms; verify the imported signature in the generated interface before relying on it.
- Annotate Sendable-ness where supported (`NS_SWIFT_SENDABLE`, `NS_SWIFT_UI_ACTOR`) so the Swift 6 checker has accurate information; without it, Objective-C types are treated as non-Sendable.

Nullability is a promise, not a runtime check. If an Objective-C method marked `nonnull` returns `nil`, Swift behaviour is undefined in practice and often crashes far from the cause. Audit implementations when adding annotations.

## Exposing Swift to Objective-C

```swift
@objc(ORDReceiptFormatter)             // stable Objective-C name
public final class ReceiptFormatter: NSObject {
    @objc public func format(_ total: NSDecimalNumber, currency: String) -> String { ... }
    public func format(_ total: Decimal) -> String { ... } // Swift-only overload
}
```
- Prefer `@objc` on individual members over `@objcMembers` on the class; every `@objc` member adds dynamic dispatch metadata and API surface.
- `dynamic` is required only for key-value observing or method swizzling; avoid swizzling in new code.
- Swift errors thrown from `@objc` methods appear as `NSError **` parameters in Objective-C.
- Swift classes cannot be subclassed from Objective-C. Keep Objective-C classes that have Objective-C subclasses in Objective-C until the subclasses move.

## Memory management differences

| Topic | Objective-C | Swift |
|---|---|---|
| Object lifetime | ARC (or manual retain/release in legacy files built with `-fno-objc-arc`) | ARC |
| Weak reference | `__weak`, `weak` property | `weak var` (optional) |
| Non-owning, no zeroing | `__unsafe_unretained`, `assign` on object properties | `unowned(unsafe)`; prefer `weak` |
| Block/closure capture | blocks capture `self` strongly; use `__weak typeof(self) weakSelf = self;` | closures capture strongly; use `[weak self]` |
| Core Foundation objects | manual `CFRetain`/`CFRelease`, `__bridge`, `__bridge_transfer`, `__bridge_retained` | annotated CF APIs are managed automatically; unannotated ones return `Unmanaged<T>` |

Rules for Core Foundation and unannotated C APIs:
- `Unmanaged<T>` from an API following the Create or Copy rule: call `takeRetainedValue()` once. From a Get API: `takeUnretainedValue()`. Getting this wrong leaks or over-releases.
- `assign` object properties in old Objective-C headers are dangling-pointer risks once Swift holds the only other reference; convert them to `weak`.
- Files compiled with manual reference counting must not be mixed carelessly into ARC files; migrate them to ARC first (Xcode's "Convert to Objective-C ARC" refactoring) before touching them from Swift.

## Mixed-language targets

- Keep the bridging header small and stable; each change recompiles every Swift file in the target.
- Prefer moving Objective-C code into its own framework or SwiftPM target with a module map once it is large; this replaces the bridging header with a module import and clarifies boundaries.
- SwiftPM supports C-family targets, but a single SwiftPM target cannot mix Swift and Objective-C sources; split into separate targets.
- Build settings that matter: "Defines Module" for frameworks, "Objective-C Generated Interface Header Name", "Install Objective-C Compatibility Header".
- Check the generated header (`<Module>-Swift.h` in derived data) when Objective-C cannot see a Swift symbol: if it is missing, the declaration is not `@objc`-representable or not visible enough.

## Migration procedure

1. Inventory Objective-C classes and their dependants. Annotate nullability and generics across headers first; this alone improves Swift call sites and surfaces hidden `nil` handling.
2. Pick a class with no Objective-C subclasses and few dependants.
3. Create a Swift file with the same responsibilities; import the Objective-C dependencies it needs through the bridging header.
4. Give the Swift class `@objc(OriginalName)` or use `NS_SWIFT_NAME`-compatible names so existing Objective-C callers keep compiling; forward-declare it with `@class` in headers and import `-Swift.h` in `.m` files.
5. Port tests first or alongside, running them against both implementations where practical.
6. Remove the Objective-C `.m` and `.h` files, drop the header from the bridging header, and fix callers.
7. After callers are Swift-only, remove `@objc` and `NSObject` inheritance where no longer needed and consider converting to a struct or actor.
8. Enable complete concurrency checking on the migrated code before moving on; Objective-C-era threading assumptions (main-thread callbacks, `@synchronized`) need explicit isolation in Swift.

## Common pitfalls

- Crash on a Swift non-optional that came from Objective-C -> missing or wrong nullability -> annotate and audit the implementation.
- `-Swift.h` not found or missing a class -> wrong module name, header imported in a `.h`, class not `@objc`-visible -> import it only in `.m`, check the generated header.
- Retain cycle between a Swift object and an Objective-C block -> block captures `self` strongly on the Objective-C side -> `__weak` capture in Objective-C.
- Selector-based APIs (`#selector`, target-action, `NotificationCenter` with selectors) fail at runtime -> method not `@objc` -> mark it `@objc` or move to closure-based APIs.
- `@synchronized` semantics lost after migration -> replace with an actor or `Mutex`, not ad hoc queues.
