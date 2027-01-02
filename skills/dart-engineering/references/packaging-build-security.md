# Dart packaging, build and security

Use this reference for pub dependency resolution, lock files, workspaces and advisories, analysis and formatting configuration, `package:test`, Flutter build modes, tree shaking, obfuscation, secure storage and SDK upgrades. Details were checked against dart.dev and docs.flutter.dev; confirm flags for the installed SDK.

## Pub and lock files

| Item | Practice |
|---|---|
| `pubspec.lock` in an application (app, server, CLI) | Commit it; every build resolves the same versions. |
| `pubspec.lock` in a library package | Do not commit it (official guidance); consumers resolve their own graph. Test against lowest and latest versions instead. |
| CI and deployment | `dart pub get --enforce-lockfile` (or `flutter pub get --enforce-lockfile`) fails if `pubspec.yaml` and the lock disagree or if a downloaded package's content hash differs from the lock. |
| Finding updates | `dart pub outdated` shows upgradable and resolvable versions; `dart pub upgrade --major-versions` rewrites constraints; review changelogs before accepting. |
| Version constraints | Caret constraints (`^1.4.0`) for dependencies; avoid `any`; `dependency_overrides` only temporarily and never in published packages. |
| Lowest-version check for libraries | `dart pub downgrade` then run tests, so declared lower bounds are real. |

## Workspaces

Pub workspaces (Dart 3.6+) resolve several packages in one repository together:

```yaml
# root pubspec.yaml
name: _
publish_to: none
environment:
  sdk: ^3.6.0
workspace:
  - packages/core
  - packages/app
```
```yaml
# packages/core/pubspec.yaml
name: core
environment:
  sdk: ^3.6.0
resolution: workspace
```
- One shared `pubspec.lock` at the root; all members get consistent versions and the analyser loads the workspace once.
- Each member's SDK constraint must allow workspaces.

## Security advisories

- `dart pub get` and `dart pub upgrade` display security advisories affecting resolved versions; the data comes from the GitHub Advisory Database for the pub ecosystem.
- Fix by upgrading the affected package. If an advisory does not apply, record it in `pubspec.yaml` with the reason in a comment:

```yaml
ignored_advisories:
  - GHSA-xxxx-xxxx-xxxx   # not reachable: we never call the affected API; review 2027-07
```
- Advisories cover known vulnerabilities only; package selection still needs review of maintainer, publisher verification, scores and native code (see `dependency-engineering`).

## Analysis and lints

- `package:lints` (`core`, `recommended`) for Dart and `package:flutter_lints` for Flutter are the official baselines; add rules deliberately.
- Enable strict analyser modes: `strict-casts` (no implicit downcasts from `dynamic`), `strict-inference`, `strict-raw-types`.
- Useful additional rules: `unawaited_futures`, `discarded_futures`, `avoid_dynamic_calls`, `cancel_subscriptions`, `close_sinks`, `use_build_context_synchronously`, `prefer_const_constructors`.
- `dart fix --dry-run` lists automated fixes for deprecated APIs and lint violations; apply with `dart fix --apply` and review the diff.
- CI: `dart analyze --fatal-infos` (or `flutter analyze`). Suppressions (`// ignore: rule_name`) carry a reason.

## Formatting

- `dart format .` applies the official style; CI uses `dart format --output=none --set-exit-if-changed .`.
- From language version 3.7 the formatter uses the "tall" style and supports configuration in `analysis_options.yaml`: `formatter: page_width: 100`; from 3.8, `trailing_commas: preserve`.
- Inline controls: `// dart format off` and `// dart format on` around a region; `// dart format width=123` at the top of a file.
- Upgrading the language version can reformat large parts of a codebase; commit formatting separately from behaviour changes.

## package:test

```dart
import 'package:test/test.dart';

void main() {
  group('parseLatLon', () {
    test('parses two numbers', () {
      expect(parseLatLon('1.5,2'), equals((1.5, 2.0)));
    });
    test('rejects bad input', () {
      expect(() => parseLatLon('x'), throwsFormatException);
    });
  });
}
```
- `dart test` runs tests in parallel across files; `--platform chrome` runs browser tests; tags and `dart_test.yaml` configure suites.
- Use `fake_async` for timers and `package:clock` to inject time; avoid real delays.
- Mocks: `mocktail` (no code generation) or `mockito` with generation; prefer fakes for simple collaborators.
- Property-style testing is available from third-party packages; use it for parsers and serialisers, following the property-test rule in [engineering rules](../../../principles/engineering-rules.json).
- Coverage: `dart test --coverage=coverage` then format with `package:coverage`; `flutter test --coverage` writes `coverage/lcov.info`.

## Build modes and output

| Mode | Dart compilation | Use |
|---|---|---|
| Debug | JIT on device, assertions on, hot reload; web uses the development compiler without tree shaking | development only |
| Profile | AOT with tracing hooks; not available on emulators and simulators | performance measurement with DevTools |
| Release | AOT, assertions off, tree-shaken; web output is minified and tree-shaken (dart2js) or compiled to WebAssembly | shipping |

- Tree shaking removes unreachable code in release builds; reflection (`dart:mirrors`) is unavailable in Flutter for this reason.
- Flutter also tree-shakes icon fonts in release builds; dynamic `IconData` construction defeats it (build fails or requires `--no-tree-shake-icons`).
- Inspect size with `flutter build apk --analyze-size` (and equivalents for other targets) and the DevTools App Size tool; track size per release.
- Dart CLI and servers: `dart compile exe` produces a self-contained native executable; `dart compile aot-snapshot` produces a smaller snapshot run with `dartaotruntime`; `dart compile js` and `dart compile wasm` target the web.
- `--dart-define` and `--dart-define-from-file` inject compile-time constants; they are embedded in the binary and are not secret.

## Obfuscation and symbols

```text
flutter build apk --release --obfuscate --split-debug-info=build/symbols/1.4.2
flutter symbolize -i crash_stack.txt -d build/symbols/1.4.2/app.android-arm64.symbols
```
- Works for release builds of Android, iOS, macOS, Linux and Windows; web builds are minified instead and do not support this flag.
- Obfuscation renames Dart symbols; it does not encrypt strings, assets or resources, and it does not prevent reverse engineering. It raises attacker cost only.
- Keep the symbol directory for every shipped build, stored privately; without it, obfuscated stack traces cannot be read.
- Code using `runtimeType.toString()` or enum and class names for logic breaks under obfuscation; use explicit string values.

## Secure storage and secrets

- Store tokens and keys in platform secure storage: Keychain on iOS and macOS, Android Keystore-backed encryption on Android. `flutter_secure_storage` (third-party) wraps these; check its current platform options and backup behaviour.
- `SharedPreferences`, files in the documents directory, assets and `--dart-define` values are readable by anyone with the device or the binary.
- Do not ship long-lived third-party API secrets in the app; use a backend that holds them and issues scoped, short-lived tokens.
- Use HTTPS; certificate pinning, if required, needs a rotation plan (see `mobile-engineering` and `web-application-security`).
- Strip personal data from logs and crash reports; `debugPrint` output is visible in device logs on some platforms.

## SDK upgrades

1. Read the Dart changelog and the Flutter release notes and breaking-change pages for each version crossed.
2. Upgrade the SDK in CI and locally together; record `dart --version` or `flutter --version`.
3. Run `dart pub get`, then `dart fix --dry-run` and `dart analyze`; address deprecations before they become removals.
4. Raise the SDK lower bound only when adopting a new language feature; for libraries this is a consumer-visible change that may need a new major or minor version.
5. Use `dart migrate` (Dart 3.14+) where it supports the intended language-version change; review its edits.
6. Reformat if the language version crosses a formatter change, in a separate commit.
7. Run unit, widget and integration tests on each target platform; re-profile key screens in profile mode on a physical device.
