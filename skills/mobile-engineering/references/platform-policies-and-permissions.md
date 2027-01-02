# Platform policies and permissions

Store and platform rules change every year. Treat the specific dates and API levels below as the position checked on 2027-01-02 and confirm them against the current Apple and Google documentation before a release.

Deadlines, toolchain requirements, ATT, lifecycle, background work, Data safety and Baseline Profiles are covered with their primary sources in [Apple and Android platform guidance](apple-android-platform-guidance.md).

## 1. Apple App Review checks before submission

| Area | Check |
|---|---|
| Review notes | New or changed features, demo credentials and any hidden or server-controlled behaviour are described in the review notes. |
| Self-contained binary | The app does not download or run code that adds or changes features after review; interpreted or bundled scripts stay within the reviewed behaviour. |
| Minimum functionality | The app offers real native value beyond a repackaged website or a thin wrapper. |
| Privacy policy | A privacy policy link is in App Store Connect and inside the app. |
| Consent and purpose strings | Every protected resource has a purpose string that states the specific use; paid or core features do not depend on consenting to unrelated data collection. |
| Permission respect | Denial leaves the app usable; the app offers an alternative and does not nag or trick the user into granting access. |
| Account deletion | Apps that let users create an account also let them start deletion of that account from inside the app. |

## 2. Apple privacy manifest and required reason APIs

- Ship a `PrivacyInfo.xcprivacy` file for the app and for each third-party SDK bundle. It declares whether the app tracks (`NSPrivacyTracking`), the tracking domains (`NSPrivacyTrackingDomains`), collected data types (`NSPrivacyCollectedDataTypes`) and accessed required reason APIs (`NSPrivacyAccessedAPITypes`).
- Required reason APIs (for example file timestamps, system boot time, disk space and user defaults) need one of Apple's approved reasons. Uploads that use them without a declaration are rejected. Never use them for fingerprinting.
- Every executable or dynamic library bundle needs its own manifest; an SDK cannot rely on the host app's manifest. SDKs on Apple's commonly used list also need a signature.
- Generate the Xcode privacy report from an archive and reconcile it with the App Store privacy labels before submission.

## 3. Google Play target API level

- New apps and updates must target the API level that Google Play currently requires for each form factor. On 2027-01-02 that was Android 16 (API 36) for phone and tablet apps, with lower levels for Wear OS, Android Automotive, TV and XR.
- Existing apps that fall below the minimum for existing apps stop being offered to new users on newer Android versions.
- Raising `targetSdkVersion` opts the app into behaviour changes. Review each intermediate version's behaviour-change list and test on the newest OS before the deadline, not after.

## 4. Runtime permissions

Dangerous permissions are granted at run time on Android 6.0 (API 23) and later; iOS grants every protected resource at run time.

1. Request at the moment the user starts the feature that needs it, not at launch.
2. Before each protected operation, check whether access is currently granted; users can revoke it in settings at any time and some grants are one-time.
3. If the platform indicates a rationale is appropriate (`shouldShowRequestPermissionRationale` on Android), explain the benefit in the UI first and let the user cancel.
4. On denial, keep the rest of the app working and offer a path to settings only when the user asks for the feature again.
5. Do not assume permission groups or grant behaviour stay fixed across OS versions; request each permission you use.
6. Request the least-precise access that works (approximate rather than precise location, the photo picker rather than full library access).
7. Expect system privacy indicators for camera and microphone use, and make sure they appear only when the user expects them.

## 5. Android architecture guidance

- Use a single activity where practical, and never keep app state or data in activities, fragments or services, because the system can destroy them at any time.
- Separate a UI layer (UI elements and state holders) from a data layer (repositories and data sources), adding a domain layer only when reuse or complexity justifies it.
- Give each data type one source of truth; for offline-first apps that is the local database.
- Drive the UI from observable state models that survive configuration changes, with unidirectional data flow: state goes down, events go up.
- Design adaptive layouts that work across phones, foldables, tablets and windowed modes instead of locking orientation.

## 6. Touch targets and platform sizes

- iOS: controls default to about 44x44 points; keep hit areas at that size even when the visible glyph is smaller.
- Android: touch targets of at least 48x48 dp, with spacing so adjacent targets are not activated by mistake.
- Test with the largest system font size and with screen readers on both platforms.

## 7. Release checklist additions

- [ ] Privacy manifests present for the app and every SDK; Xcode privacy report matches the App Store labels.
- [ ] Google Play target API level meets the current requirement for each form factor.
- [ ] Purpose strings and Play Data safety form match actual collection.
- [ ] Permission denial, revocation and one-time grants tested.
- [ ] In-app account deletion works end to end where accounts exist.
- [ ] Review notes describe new features and any server-controlled behaviour.

## Platform code patterns

### Keychain storage (Swift)
```swift
import Security

func saveToken(_ token: Data, account: String) -> OSStatus {
    let base: [String: Any] = [
        kSecClass as String: kSecClassGenericPassword,
        kSecAttrAccount as String: account,
    ]
    SecItemDelete(base as CFDictionary)
    var attrs = base
    attrs[kSecValueData as String] = token
    attrs[kSecAttrAccessible as String] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
    return SecItemAdd(attrs as CFDictionary, nil)
}
```
`ThisDeviceOnly` accessibility classes are excluded from device-to-device migration and encrypted backups restored to other devices.

### Background work (Kotlin, WorkManager)
```kotlin
val request = OneTimeWorkRequestBuilder<SyncWorker>()
    .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
    .setBackoffCriteria(BackoffPolicy.EXPONENTIAL, 30, TimeUnit.SECONDS)
    .build()
WorkManager.getInstance(context)
    .enqueueUniqueWork("sync", ExistingWorkPolicy.KEEP, request)
```
Unique work prevents duplicate sync jobs; the OS decides exact timing.
