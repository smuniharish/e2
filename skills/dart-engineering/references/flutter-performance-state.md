# Flutter performance and state

Use this reference for widget rebuild behaviour, state management trade-offs, platform channels, DevTools procedures, jank diagnosis and memory leaks in Flutter apps. Measurement method follows `performance-engineering`; platform budgets follow `mobile-engineering`. Details were checked against the Flutter documentation (docs.flutter.dev); Flutter versions change often, so confirm behaviour for the SDK in use.

## How rebuilds work

- `setState`, an `InheritedWidget` change or a listenable notification marks elements dirty; the next frame calls `build` on them and compares the new widgets with the old ones.
- If the new widget is identical (the same `const` instance), Flutter skips the subtree. If it has the same runtime type and key, the element is updated in place; otherwise the subtree is recreated and state is lost.
- `build` must be cheap and side-effect free: no network calls, no heavy computation, no object creation that triggers listeners.
- `context.dependOnInheritedWidgetOfExactType` (and `Theme.of`, `MediaQuery.of`) subscribe the widget to changes; use the narrow `MediaQuery.sizeOf(context)` style accessors to avoid rebuilding on unrelated changes.

Practices:
- Extract widget classes rather than helper methods that return widgets; a class can be `const` and has its own element, so it rebuilds independently.
- Put `const` on constructors and instances wherever inputs are compile-time constants; enable `prefer_const_constructors` and `prefer_const_literals_to_create_immutables`.
- Keep state as low in the tree as possible; lift it only as far as the nearest common ancestor of the widgets that need it.
- Use the `child` parameter of builders (`AnimatedBuilder`, `ValueListenableBuilder`, `Consumer`) for parts that do not depend on the changing value.

## Keys

| Situation | Key |
|---|---|
| Items in a list that can reorder, insert or remove | `ValueKey(item.id)` |
| Preserve state when a widget moves in the tree | `GlobalKey` (costly; use sparingly) |
| Force recreation when an identity changes | `ValueKey(newIdentity)` on the subtree root |
Never use the list index as a key for reorderable lists; state jumps to the wrong item.

## State management trade-offs

| Approach | Strengths | Costs |
|---|---|---|
| `setState` | simplest, no dependencies | only local; lifting state up causes broad rebuilds |
| `InheritedWidget` / `InheritedNotifier` | built in, efficient dependency tracking | boilerplate; manual disposal |
| `ChangeNotifier` / `ValueNotifier` with `ListenableBuilder` | built in, simple | coarse notifications; easy to forget `dispose` |
| Provider (third-party) | thin layer over InheritedWidget, widely used | runtime lookup errors if a provider is missing |
| Riverpod (third-party) | compile-safe providers, testable, no BuildContext needed for reads | new concepts, code generation optional |
| BLoC / Cubit (third-party) | explicit events and states, good for audit and testing of transitions | verbosity for simple screens |

Whatever the choice:
- One source of truth per piece of state; derived values are computed, not stored twice.
- UI reads state and sends intents; repositories and services hold no widget references.
- Dispose controllers, notifiers and subscriptions owned by a widget in `dispose`.
- Test state classes without widgets, then add a few widget tests for wiring.

## Lists, images and layout

- `ListView.builder`, `GridView.builder` and slivers build only visible children; `ListView(children: [...])` builds everything.
- Provide `itemExtent` or `prototypeItem` when row heights are fixed; scrolling becomes cheaper and jump-to-index works.
- Avoid `shrinkWrap: true` on long lists inside other scrollables; use `CustomScrollView` with slivers.
- Avoid intrinsic sizing widgets (`IntrinsicHeight`, `IntrinsicWidth`) in lists; they cause extra layout passes.
- Decode images at display size (`cacheWidth`, `cacheHeight`, or `ResizeImage`); full-resolution decode wastes memory and raster time.
- `Opacity` and `ClipPath` on large animated subtrees can trigger `saveLayer`; prefer `FadeTransition`, `AnimatedOpacity` on small widgets, or colour alpha.
- `RepaintBoundary` isolates frequently repainting parts (animations, video) from static content; verify with the repaint rainbow, because each boundary costs memory.

## Platform channels

```dart
const _channel = MethodChannel('com.example.app/battery');

Future<int?> batteryLevel() async {
  try {
    return await _channel.invokeMethod<int>('getBatteryLevel');
  } on PlatformException catch (e) {
    log('battery unavailable: ${e.code}');   // no personal data in logs
    return null;
  } on MissingPluginException {
    return null;                              // platform without an implementation
  }
}
```
- Use a unique reverse-domain channel name; keep method names and argument shapes in one documented contract, or generate both sides with Pigeon for type safety.
- Method channel handlers on the platform side run on the platform main thread by default; long native work there blocks the platform UI. Move it to a background queue or task queue on the native side.
- Values cross through the standard message codec (null, bool, numbers, strings, typed data, lists, maps); anything else fails at runtime.
- Validate arguments on both sides; a platform channel is a trust boundary if native code handles intents, deep links or other apps' data.
- Native side code review belongs to `swift-engineering` (iOS, macOS) or `mobile-engineering` (Android, Kotlin).

## DevTools procedure for jank

1. Build in profile mode on a physical device (`flutter run --profile`); profile mode is not available on emulators and simulators, and debug mode numbers are meaningless.
2. Open DevTools Performance; reproduce the interaction; look at frame bars. Frames over budget are highlighted.
3. Decide which thread is slow: UI thread (Dart build, layout, paint recording) or raster thread (GPU work).
4. UI thread: enable widget build tracking, find the rebuilding subtree, and use the CPU Profiler bottom-up view for hot Dart functions.
5. Raster thread: check for `saveLayer`, large images, clips and shadows; use the performance overlay and the "highlight oversized images" option.
6. First-run stutter in animations: check the renderer (Impeller is the default on iOS and on modern Android), then re-measure; shader compilation jank is renderer-specific.
7. Change one thing, re-measure on the same device and build, and record frame time percentiles before and after.

## Memory leaks

- DevTools Memory view: take a heap snapshot, repeat the navigation several times, take another, and diff. Growing counts of a screen's state objects indicate a leak.
- Usual causes: listeners added to long-lived notifiers and never removed, `StreamSubscription` not cancelled, `AnimationController` or `TextEditingController` not disposed, closures in static caches capturing `BuildContext`.
- `package:leak_tracker` (used by `flutter_test`) can report undisposed objects in widget tests; enable it where the Flutter SDK supports it.
- Never store `BuildContext` beyond the synchronous call; after an `await`, check `context.mounted` before using it.

## Widget and golden tests

```dart
testWidgets('shows empty state', (tester) async {
  await tester.pumpWidget(const MaterialApp(home: OrdersPage(orders: [])));
  expect(find.text('No orders yet'), findsOneWidget);
});
```
- `pump()` advances one frame; `pump(duration)` advances fake time; `pumpAndSettle()` waits for animations but hangs on infinite animations, so prefer explicit durations.
- Golden tests depend on fonts and platform rendering; run them on one pinned platform in CI and document how to update goldens.
- Integration tests (`integration_test` package) run on devices or emulators; use them for flows, not for every branch.
