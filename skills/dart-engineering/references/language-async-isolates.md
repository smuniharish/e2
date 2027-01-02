# Dart language, async and isolates

Use this reference for Dart 3 language features, null safety, async code and isolates. Versions were checked against the Dart language documentation and the Dart changelog; re-check for the SDK in use, because the language version of a package comes from the lower bound of its SDK constraint.

## Language version

```yaml
environment:
  sdk: ^3.8.0   # language version 3.8 for this package's libraries
```
- Features gated by language version are unavailable below it even on a newer SDK; raising the lower bound forces every consumer onto a newer SDK.
- A library can pin an older version with `// @dart=3.5` at the top; use only as a temporary migration aid.
- Notable gates: class modifiers other than `abstract` need 3.0; configurable formatter options need 3.7; `trailing_commas: preserve` needs 3.8; flow analysis assumes sound null safety from 3.9; dot shorthands need 3.10; private named parameters 3.12; primary constructors 3.13 (language version 3.13 also makes `final` on ordinary function parameters a compile-time error). Dart 3.14 added no new language features but added `dart migrate` to help move packages between language versions.

## Null safety

| Construct | Meaning | Guidance |
|---|---|---|
| `String?` | may be null | handle with `if (x != null)`, `??`, `?.`, or patterns |
| `x!` | runtime assertion, throws if null | only where an invariant guarantees non-null; never on external data |
| `late final T x;` | initialised later, checked on read | acceptable for fields set in `initState`; otherwise prefer constructor initialisation |
| `required` named parameter | caller must pass it | use for non-nullable named parameters without a sensible default |

Type promotion works on local variables and, since Dart 3.2, on private final fields; it does not work on public fields or getters, because another implementation could return a different value. Copy to a local first:

```dart
final user = this.user;          // promotes, unlike this.user
if (user != null) greet(user.name);
```

## Records, patterns and exhaustiveness

```dart
(double lat, double lon) parseLatLon(String s) {
  final parts = s.split(',');
  if (parts case [final a, final b]) {
    return (double.parse(a), double.parse(b));
  }
  throw FormatException('expected "lat,lon"', s);
}

final (lat, lon) = parseLatLon('51.5,-0.12');     // destructuring declaration

String describe(Object? json) => switch (json) {
      {'type': 'point', 'x': num x, 'y': num y} => 'point($x, $y)',
      [] => 'empty list',
      [final first, ...] => 'list starting with $first',
      String s when s.isEmpty => 'empty string',
      _ => 'unknown',
    };
```
- Records have structural equality and are immutable; use them for small local groupings, and classes for domain types with behaviour and names that appear in APIs.
- `switch` expressions over sealed types, enums and `bool` are checked for exhaustiveness; avoid `_` or `default` on sealed types, because it silences the check when a new subtype is added.
- Map patterns match when the listed keys are present; extra keys are ignored. List patterns need an exact length unless they use a rest element (`...`).
- Dot shorthands (3.10+) allow `.loading` where the context type is known; keep them where the type is obvious to readers.

## Class modifiers

| Modifier | Outside the library you can | Typical use |
|---|---|---|
| none | extend, implement | general classes |
| `base` | extend only (subtypes must be base, final or sealed) | guarantee inherited implementation runs |
| `interface` | implement only | contracts whose implementation should not be inherited |
| `final` | neither | closed types, value classes |
| `sealed` | neither; known subtypes enable exhaustiveness | state and result hierarchies |
| `mixin class` | use as mixin or class | shared behaviour |

Adding `final`, `base` or `sealed` to a published class is a breaking change for packages that extend or implement it; version accordingly.

## Futures and streams

- Every `Future` should be awaited, returned, or deliberately ignored with `unawaited(...)` from `dart:async`; enable the `unawaited_futures` and `discarded_futures` lints.
- Errors in a `Future` that nobody awaits go to the zone's uncaught error handler; in Flutter they surface through `PlatformDispatcher.instance.onError`.
- `Future.wait` runs futures concurrently on the same isolate (I/O overlap, not CPU parallelism); with `eagerError: false` it waits for all results before reporting the first error.
- Streams: single-subscription streams (files, HTTP bodies) can be listened to once; broadcast streams allow many listeners but drop events when nobody listens. Cancel subscriptions you own; `await for` cancels when the loop exits via `break` or an exception.
- Add timeouts at I/O boundaries (`.timeout(const Duration(seconds: 10))`) and handle `TimeoutException`.

```dart
Future<Profile> loadProfile(Uri uri, http.Client client) async {
  final response = await client.get(uri).timeout(const Duration(seconds: 10));
  if (response.statusCode != 200) {
    throw HttpFailure(response.statusCode, uri);
  }
  return Profile.fromJson(jsonDecode(response.body));
}
```

## Isolates

Isolates do not share mutable memory. Messages are copied, except for some immutable objects and `TransferableTypedData`, and `Isolate.exit` can transfer the final result without copying.

| API | Use |
|---|---|
| `Isolate.run(fn)` | one computation, returns the result; the closure and result must be sendable |
| `compute(fn, arg)` (Flutter) | wrapper with a similar role; on web it runs on the main thread |
| `Isolate.spawn` plus `ReceivePort`/`SendPort` | long-lived worker with a message protocol |
| `BackgroundIsolateBinaryMessenger` (Flutter) | platform channels from a background isolate; plugin must support it |

```dart
// Long-lived worker: request/response over ports with a typed protocol.
Future<SendPort> startWorker() async {
  final ready = ReceivePort();
  await Isolate.spawn(_worker, ready.sendPort);
  return await ready.first as SendPort;
}

void _worker(SendPort replyTo) {
  final inbox = ReceivePort();
  replyTo.send(inbox.sendPort);
  inbox.listen((message) {
    if (message case (String text, SendPort reply)) {
      reply.send(expensiveTransform(text));
    }
  });
}
```
Limits and pitfalls:
- Closures passed to `Isolate.run` capture their environment; capturing a large object or an unsendable one (open sockets, `ReceivePort`) fails or copies more than expected. Pass only needed data.
- Spawning an isolate costs time and memory; do not spawn per small item. Batch work or keep a worker.
- Dart web compiles to JavaScript or WebAssembly; isolates are unavailable there and web workers are a separate mechanism, so `compute` falls back to the main thread.

## Errors

- Throw `Exception` subtypes for recoverable conditions and let `Error` subtypes (`StateError`, `ArgumentError`, `RangeError`) signal programming bugs.
- Catch specific types (`on FormatException catch (e)`), keep the stack trace (`catch (e, st)`), and rethrow with `Error.throwWithStackTrace` when wrapping.
- For expected failures in domain logic, a sealed `Result` hierarchy makes callers handle both outcomes exhaustively.

```dart
sealed class Result<T> { const Result(); }
final class Ok<T> extends Result<T> { const Ok(this.value); final T value; }
final class Err<T> extends Result<T> { const Err(this.error); final Object error; }
```

## JSON and external data

- `jsonDecode` returns `dynamic`; enable `strict-casts` so implicit downcasts become errors, then validate with patterns or explicit checks.
- Code generators (`json_serializable`, `freezed`) reduce boilerplate but add `build_runner` to the toolchain; commit or regenerate generated files consistently with the team's convention.
- Reject unknown enum values explicitly instead of defaulting silently, unless forward compatibility requires a documented `unknown` case.

## FFI and interop

`dart:ffi` calls C directly; memory allocated with `malloc` or `calloc` from `package:ffi` must be freed, and pointers are not null-safe. Use `Arena` for scoped allocations and `NativeFinalizer` for owned native resources. JavaScript interop on web uses `dart:js_interop` and extension types. Treat both boundaries as untyped input and validate.
