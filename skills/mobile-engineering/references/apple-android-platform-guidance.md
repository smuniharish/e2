# Apple and Android platform guidance from primary sources

Engineering rules drawn from Apple's and Google's own developer documentation, written in E2's words. Each section names the primary source to re-read. Dates, API levels and SDK versions are the position checked on 2027-01-02; both vendors change them at least yearly, so confirm them before planning a release. Store review and policy basics (App Review checks, privacy manifest keys, runtime permission flow, touch targets) are in [platform policies and permissions](platform-policies-and-permissions.md).

## 1. Apple: build and submission requirements

Source: Apple Developer "Upcoming requirements" and "Third-party SDK requirements" pages.

| Requirement | Position on 2027-01-02 | Engineering action |
|---|---|---|
| Build toolchain | Since 28 April 2026, uploads to App Store Connect must be built with Xcode 26 and a 26-series SDK | Pin the Xcode version in CI, and plan the yearly toolchain move before Apple's cut-over date rather than after a rejected upload |
| Minimum OS | Apple's page states that from 9 September 2026 iOS and iPadOS apps must target iOS 13 or later | Check the deployment target in every target, including extensions and embedded frameworks |
| Required reason APIs | Since 1 May 2024, apps (including code from third-party SDKs) must declare an approved reason for each listed API they use | Keep `NSPrivacyAccessedAPITypes` in each bundle's privacy manifest current; re-run the check whenever an SDK is upgraded |
| Third-party SDKs on Apple's list | New apps and updates that add a listed SDK must include that SDK's privacy manifest and, when it is a binary dependency, its signature | Prefer SDK releases that ship manifests and signatures; Xcode checks that later versions of a signed SDK come from the same developer, so treat a signature mismatch as a supply-chain alert |

Apple's page also required developers to answer updated age-rating questions in App Store Connect by 31 January 2026; keep those answers aligned with actual app content after each feature change.

## 2. Apple: App Tracking Transparency

Source: Apple Developer documentation for the AppTrackingTransparency framework; App Review Guidelines, section 5.1.

- Tracking means linking data collected in your app with data from other companies' apps, websites or offline sources for advertising or measurement, or sharing it with data brokers. If the app or any embedded SDK does this, it must ask permission through ATT first (iOS 14 and later).
- Add `NSUserTrackingUsageDescription` with a specific purpose string, call `ATTrackingManager.requestTrackingAuthorization` at a moment that makes sense to the user, and read `trackingAuthorizationStatus` before any tracking code path runs, including in SDK initialisation.
- Treat `notDetermined`, `denied` and `restricted` as "do not track": no advertising identifier, no fingerprinting substitutes, no cross-app identifiers. The app must work fully either way.
- Keep the privacy manifest's `NSPrivacyTracking` and tracking domains, the App Store privacy labels and the ATT prompt consistent; a contradiction among them is a review and legal risk.

## 3. Apple: app and scene lifecycle

Source: UIKit "Managing your app's life cycle".

- From iOS 13, apps that adopt scenes receive lifecycle events per scene (`UISceneDelegate`, or the SwiftUI scene phase), not only through the app delegate. An iPad app can have several scenes in different states at once.
- Scenes move between unattached, foreground active, foreground inactive, background and suspended. The system can disconnect a background scene at any time to reclaim resources, and may relaunch it later.
- Save user data and pause timers and media when a scene leaves the foreground-active state; do not wait for termination callbacks, which are not guaranteed.
- Restore the user's place from persisted state when a scene reconnects, and release shared resources when the last scene that needs them disconnects.
- Keep work on launch and foreground transitions short; defer non-critical setup until after the first frame.

## 4. Apple: Swift concurrency and data-race safety

Source: Swift 6 concurrency migration guide (data-race safety) and the Swift language book, Concurrency chapter.

- The Swift 6 language mode turns data-race checks into compile-time errors. Adopt it module by module: enable complete checking in Swift 5 mode first, fix warnings, then switch the language mode.
- Keep UI state on the main actor (`@MainActor`), put shared mutable state behind actors, and make types that cross isolation boundaries `Sendable`. Actors are implicitly `Sendable`; classes with mutable state are not.
- Avoid `@unchecked Sendable` and `nonisolated(unsafe)` except around a documented, tested synchronisation mechanism; each use is a place where the compiler stops protecting you.
- Swift 6.2 added a setting to make a module's code main-actor isolated by default and an upcoming-feature flag that changes where nonisolated async functions run. Both change behaviour: enable them deliberately, per module, with tests.
- Cancellation is cooperative: check `Task.isCancelled` or call `try Task.checkCancellation()` in long loops, and tie tasks to view or scene lifetime so they stop when the user leaves.

## 5. Apple: Human Interface Guidelines as engineering inputs

Source: Human Interface Guidelines.

- Use system components, Dynamic Type text styles, semantic colours and SF Symbols first; they adapt to accessibility settings, dark mode and new devices without extra code.
- Support Dynamic Type up to the accessibility sizes, VoiceOver labels and traits, Reduce Motion and sufficient contrast; test each with the Accessibility Inspector and on a device.
- Respect safe areas and size classes instead of fixed device sizes, so layouts survive new screen shapes, multitasking and external displays.
- Ask for permissions in context with a clear purpose string (see section 2 and the policies reference); the HIG and App Review both expect the app to remain useful after denial.

## 6. Android: process lifecycle and state

Source: Android developer guide "Processes and app lifecycle" and "Guide to app architecture".

- Android kills processes to reclaim memory in order of importance: foreground (visible activity in focus, or running a foreground service or receiver), visible, service, then cached processes. A cached process can be killed at any time without callbacks.
- A long-running started service can be demoted after a period (the guide cites about 30 minutes), making its process easier to kill; do not rely on services to keep work alive.
- Work started on a thread from `BroadcastReceiver.onReceive` can be killed once the method returns; schedule it with WorkManager (or `goAsync` for very short tasks) instead.
- Persist UI state that must survive process death with `SavedStateHandle` or saved instance state, and data in the data layer; `ViewModel` alone survives configuration changes but not process death. Test with "Don't keep activities" and by killing the process from the IDE or `adb` while the app is in the background.

## 7. Android: background work and foreground services

Sources: Android developer guides "Background tasks overview" and "Foreground service types".

| Need | Use |
|---|---|
| Deferrable, must complete even after app exit or reboot | WorkManager (persistent work with constraints) |
| Urgent, short work started while the app is in the background | WorkManager expedited work |
| Work only while the user is in the app | Coroutines or executors scoped to the lifecycle; they are not guaranteed to finish once the app leaves a valid lifecycle state |
| User-visible ongoing task (playback, navigation, a call, an active upload the user started) | Foreground service with the correct type |
| Server-triggered updates | Firebase Cloud Messaging instead of polling |

- Apps targeting Android 12 (API 31) or higher generally cannot start a foreground service while in the background; the documented exceptions are narrow. Use expedited work instead.
- Apps targeting Android 14 (API 34) or higher must declare a foreground service type for each service and hold the matching type-specific `FOREGROUND_SERVICE_*` permission; some types also need the related runtime permission granted before the service starts (for example location or camera).
- Background location needs `ACCESS_BACKGROUND_LOCATION` from Android 10, requested separately after foreground location; Google Play reviews this permission, so justify it or avoid it.
- Test background behaviour on devices with battery optimisation enabled, after reboot and after a force stop, which cancels scheduled work until the user opens the app again.

## 8. Android: Google Play target API level and Data safety

Sources: "Meet Google Play's target API level requirement" and Play Console Help "Provide information for Google Play's Data safety section".

- From 31 August 2026, new apps and updates must target Android 16 (API 36) for phones and tablets; Wear OS and Android Automotive OS apps must target API 35, and Android TV and Android XR apps API 34. Developers could request an extension to 1 November 2026. Existing apps must target at least API 35 to stay available to new users on devices running newer Android versions. Apps that are permanently private to an organisation are exempt.
- Plan the target bump as a project: read each skipped version's behaviour changes, update libraries, and run the full test suite on the newest OS well before the deadline.
- Every app published on closed, open or production tracks needs a completed Data safety form and a privacy policy, even if it collects no data; apps only on internal testing are exempt.
- The form must include data collected or shared by SDKs in the app. The developer alone is responsible for its accuracy, and Google can take enforcement action on discrepancies. Keep an SDK data inventory in the repository and update the form as part of any SDK addition or upgrade.

## 9. Android: Baseline Profiles and startup

Source: Android developer guide "Baseline Profiles overview".

- Baseline Profiles list classes and methods used in critical journeys so they are ahead-of-time compiled at install; Google reports about 30 percent faster code execution from the first launch. Startup profiles additionally optimise DEX layout for startup.
- Generate both with the Baseline Profile Gradle plugin and Macrobenchmark tests that drive real journeys (startup, first scroll, key screens), and commit the generated files so builds are reproducible.
- Generate profiles on a non-obfuscated build (minification off for the generator variant) and ship a release build minified with R8, which rewrites the profile rules to the obfuscated names.
- Measure before and after with Macrobenchmark on physical devices (compilation mode `None` versus the profile), and regenerate profiles when critical journeys change.

## 10. Verification checklist

- [ ] Toolchain and deployment targets meet Apple's current upload requirements; SDK manifests and signatures present.
- [ ] ATT prompt, privacy manifest tracking fields and App Store labels agree; no tracking path runs before authorisation.
- [ ] Scene and process death tested on both platforms, with state restored.
- [ ] Swift modules compile in Swift 6 mode or have a recorded migration plan; no unreviewed `@unchecked Sendable`.
- [ ] Background work uses WorkManager or typed foreground services; behaviour tested after reboot, force stop and with battery optimisation.
- [ ] Play target API level meets the current form-factor requirement; Data safety form matches the SDK inventory.
- [ ] Baseline and startup profiles generated, committed and shown to improve startup in Macrobenchmark.
