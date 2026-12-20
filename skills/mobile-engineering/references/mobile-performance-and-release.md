# Mobile performance and release

Detailed procedures for diagnosing mobile performance and releasing safely. Freshness: tool names, flags, store policies and rollout mechanics change; verify against current Apple, Google and framework documentation; last reviewed 2026-12.

## 1. Measurement principles

- Profile release-like builds (profileable or release configuration). Debug builds disable optimisations, and cross-platform debug builds add development tooling that distorts timings.
- Measure on the lowest-tier supported device, not a flagship or simulator, for final numbers. Simulators and emulators are fine for functional testing and rough relative comparisons.
- Capture one focused flow per trace with clear start and stop points; broad "use the app for a while" captures cannot be attributed.
- Repeat runs (at least 5) and report median and spread; thermal throttling and background activity cause variance.
- Record device model, OS version, build type and app version with every result.

## 2. Startup

| Start type | Meaning |
|---|---|
| Cold | Process not running; includes process creation, runtime init, app init, first frame |
| Warm | Process alive but activity/scene recreated |
| Hot | App brought to foreground with everything in memory |

Diagnosis steps:
1. Measure time to first frame and time to fully drawn/interactive for cold start.
2. Capture a system trace (Instruments App Launch template on iOS; a Perfetto or Android Studio system trace on Android) of a cold start.
3. Look on the main thread for: SDK initialisation, synchronous disk or database reads, dependency-injection graph construction, large layout inflation, JavaScript bundle load and evaluation (React Native), font and image loading.
4. Fix: defer non-essential SDKs until after first frame, lazy-initialise dependencies, move I/O off the main thread, reduce first-screen complexity, and for Android generate baseline profiles where the toolchain supports it; for React Native ensure the bytecode-compiled engine is used and keep the initial bundle small.

Android quick check (verify flags for the installed tools):
```bash
adb shell am start -W -n com.example.app/.MainActivity
# reports TotalTime and WaitTime for the launch
```

## 3. Frame timing and jank

Budget per frame: about 16.7 ms at 60 Hz, 8.3 ms at 120 Hz. Work exceeding the budget on the UI or render thread drops frames.

Android:
```bash
adb shell dumpsys gfxinfo com.example.app reset
# perform the scroll or animation once
adb shell dumpsys gfxinfo com.example.app
# inspect janky frame counts and percentiles
```
For root cause, record a system trace and inspect the main and render threads for long slices, garbage collection, lock contention, binder calls and layout passes.

iOS: use Instruments (Animation Hitches, Time Profiler) on device; look for main-thread work during scrolling such as text measurement, image decoding and synchronous Core Data or file access.

Common fixes:
- Recycle list cells (RecyclerView/LazyColumn, UITableView/UICollectionView/List with stable identity, FlashList or FlatList with tuned props in React Native).
- Give heterogeneous list items explicit types so recycling reuses compatible views.
- Precompute or cache expensive per-item values outside render.
- Downsample images to display size and decode off the main thread; cache decoded images.
- Animate transform and opacity; avoid animating layout properties.
- In React Native, run animations on the UI thread (native driver or a worklet-based animation library) and avoid passing new inline objects and callbacks to memoised list items.
- In Compose, keep parameters stable, use `remember` and `derivedStateOf` for derived values and provide `key`s in lazy lists; in SwiftUI keep view bodies cheap and identities stable.

## 4. Memory and leaks

- Android: inspect `adb shell dumpsys meminfo <package>` before and after a repeated flow; capture a heap dump and look for retained activities, fragments or views; leak-detection libraries in debug builds catch common leaks.
- iOS: use the Memory Graph debugger or Instruments Leaks/Allocations; compare memgraphs before and after repeating a flow; look for retain cycles in closures capturing `self` strongly.
- Repeating a navigate-in/navigate-out flow 10 times should return memory to a stable plateau; steady growth indicates a leak.
- Respond to memory warnings and trim callbacks by releasing caches.

## 5. Battery and network efficiency

- Batch network calls and background work; each radio wake-up has a tail cost.
- Prefer push notifications over polling for server-initiated updates.
- Use the coarsest location accuracy and lowest frequency that meets the need; stop updates when not visible.
- Compress payloads, paginate, and use conditional requests (`ETag`/`If-None-Match`) to avoid re-downloading unchanged data.
- Respect low-power and data-saver modes by deferring prefetching.

## 6. Accessibility on mobile

| Check | iOS | Android |
|---|---|---|
| Label for icon-only control | `accessibilityLabel` | `contentDescription` (Views) or `Modifier.semantics { contentDescription = ... }` |
| Role/trait | `accessibilityTraits` / SwiftUI `.accessibilityAddTraits(.isButton)` | `Role.Button` in semantics, or use a Button component |
| Font scaling | Dynamic Type text styles | `sp` units; test at largest font scale |
| Grouping | `accessibilityElement(children: .combine)` | `Modifier.semantics(mergeDescendants = true)` |
| Screen reader | VoiceOver | TalkBack |

Touch targets: platform guidance is about 44x44 points on iOS and 48x48 dp on Android; WCAG 2.2 AA minimum is 24x24 CSS pixels or adequate spacing. Design to the platform guidance.

React Native equivalents: `accessibilityLabel`, `accessibilityRole`, `accessibilityState`, `accessible`; test with the real screen reader, not only props inspection.

## 7. Push notifications

- Request notification permission after the user understands the value (for example after enabling a feature), not at first launch.
- Register device tokens with the backend tied to the authenticated user; remove on logout; handle token rotation.
- Do not put sensitive personal data in notification payloads; they may appear on lock screens and pass through platform push services. Send an identifier and fetch content after authentication.
- Handle notification taps from terminated, background and foreground states and route through the same validated deep-link handler.

## 8. Release pipeline

1. Automated build with signing keys from a secret store; reproducible version and build numbers.
2. Internal testing track / TestFlight internal group for smoke tests on real devices.
3. Beta track with broader testers; monitor crashes and feedback.
4. Production phased/staged rollout. Example gates (set your own thresholds from historical baselines):

| Stage | Exposure | Hold | Proceed if |
|---|---|---|---|
| 1 | 1-5% | 24-48 h | Crash-free sessions and ANR rate no worse than previous release; no new top crash |
| 2 | 10-20% | 24-48 h | Same, plus key business metrics stable |
| 3 | 50% | 24 h | Same |
| 4 | 100% | - | - |

5. Halt the rollout on breach; on Android a halted staged rollout stops new installs of that version; on iOS phased release follows a fixed 7-day schedule (1% to 100% of automatic-update users) and can be paused for up to 30 days in total, although anyone can still download the update manually from the store. Users who already updated keep the version, so a fix-forward build and server-side feature flags are the real rollback mechanisms.
6. Upload symbol files (dSYM, ProGuard/R8 mapping, source maps for JavaScript bundles) for every build so crashes are symbolicated.

## 9. Forced update implementation

```json
{
  "minimumSupportedVersion": "4.12.0",
  "latestVersion": "4.15.2",
  "updateUrlIos": "https://apps.apple.com/app/id000000000",
  "updateUrlAndroid": "https://play.google.com/store/apps/details?id=com.example.app"
}
```
- Fetch at startup and on foreground with a short timeout; cache the last value; fail open (allow use) if the config cannot be fetched, unless a security policy requires fail closed.
- Compare versions semantically, not as strings ("4.9.0" < "4.12.0").
- Show a blocking screen only below `minimumSupportedVersion`; show a dismissible prompt below `latestVersion`.
- Android also offers an in-app update API for immediate or flexible updates; verify current availability and policy.

## 10. Device testing matrix

| Dimension | Minimum coverage |
|---|---|
| OS versions | Oldest supported, current, current beta before major OS release |
| Device class | Low-memory Android device, mid-range Android, oldest supported iPhone, current iPhone, a tablet if supported |
| Network | Offline, high-latency 3G-like profile, switching Wi-Fi to cellular mid-request |
| Settings | Largest font scale, dark mode, right-to-left locale, reduced motion, screen reader on |
| State | Fresh install, upgrade from previous version, process death and restore, low storage |

Automate functional flows with platform UI test frameworks (XCUITest, Espresso/Compose testing) or a cross-platform runner, run them on emulators in CI, and schedule a smaller real-device pass before each release.

## 11. Release readiness checklist

- [ ] Cold start and frame timing measured on low-end device; no regression.
- [ ] Memory plateau verified for repeated navigation.
- [ ] Offline, conflict and process-death tests pass.
- [ ] Privacy declarations and permission purpose strings match actual data use.
- [ ] Symbols uploaded; crash reporting verified with a test crash in a non-production build.
- [ ] Minimum-supported-version config updated if this release fixes a security issue.
- [ ] Rollout gates, owners and halt criteria documented.
