# Packaging, testing and security

Freshness: checked against the Cabal user guide (stable), Stack project configuration docs, the GHC User's Guide for GHC 9.14 and the Haskell Security Response Team repository on 2027-01-02. Check the docs for the installed tool versions before relying on flags.

## 1. Toolchain installation with GHCup

GHCup installs and switches GHC, cabal-install, Stack and the Haskell Language Server (HLS).
```text
ghcup tui                         # interactive view of installed and recommended versions
ghcup install ghc 9.14.2 && ghcup set ghc 9.14.2
ghcup install cabal recommended
ghc --numeric-version; cabal --version
```
- HLS binaries are built per GHC version; pick a GHC that the installed HLS supports, or editor features silently degrade.
- In CI, pin exact GHC and cabal versions (for example with the `haskell-actions/setup` action or a container image) rather than "latest".
- Stack users can let Stack install the GHC matching the snapshot, or configure Stack to use GHCup-installed compilers; pick one mechanism per project.

## 2. cabal projects

### Layout
```text
cabal.project            -- packages: ., index-state, constraints
cabal.project.freeze     -- optional exact versions (cabal freeze)
orders.cabal             -- package description
src/  app/  test/  bench/
```

```cabal
-- cabal.project
packages: .
index-state: 2026-12-15T00:00:00Z
tests: True
package orders
  ghc-options: -Werror
```

- `index-state` fixes which Hackage index snapshot the solver sees, so new releases and metadata revisions after that date do not change the plan. Update it deliberately in its own change.
- `cabal freeze` writes exact constraints for every dependency; commit it for applications, not for libraries.
- `constraints: foo ==1.2.3` pins a single package; `allow-newer: foo:base` relaxes one bound and should be temporary, with a linked upstream issue.

### Bounds and the PVP
- Version numbers are `A.B.C.D`; `A.B` is the major version. A breaking API change requires a major bump; additions require at least a minor bump.
- Give every dependency a lower bound you have built against and an upper bound below the next major version: `text >=2.0 && <2.2`, or `containers ^>=0.7` (meaning `>=0.7 && <0.8`).
- `cabal gen-bounds` suggests bounds from the current plan; `cabal outdated` lists dependencies whose newer versions fall outside your bounds.
- Hackage metadata revisions let maintainers and trustees adjust bounds of an already published version without a new upload. A previously working build can therefore change plan if the index is not pinned; conversely, fix a published bad bound with a revision rather than a new release when only metadata is wrong.
- `cabal check` validates the package description before `cabal upload`; run it in CI for libraries. Publish candidates first (`cabal upload` without `--publish`) and inspect the candidate page.

### Common commands
```text
cabal update                                   # refresh the index (respecting index-state when solving)
cabal build all --enable-tests --enable-benchmarks
cabal test all --test-show-details=direct
cabal run orders-cli -- --help
cabal haddock --haddock-all
cabal sdist && cabal check
```

## 3. Stack projects

```yaml
# stack.yaml
snapshot: lts-NN.MM          # an exact Stackage LTS snapshot; never "lts" alone
packages:
  - .
extra-deps:
  - some-package-1.2.3@sha256:<hash>,<size>
```
- `snapshot` is the current key name; older files use `resolver`, which Stack still reads.
- Commit `stack.yaml.lock`, which records hashes for snapshot and extra-deps.
- Stack reads the `.cabal` file (or generates it from `package.yaml` when hpack is used); keep one source of truth and commit the generated `.cabal` if consumers use cabal.
- Replace `lts-NN.MM` with the exact snapshot your project has validated.

## 4. Warnings, linting and formatting

Recommended GHC options for CI:
```cabal
ghc-options: -Wall -Wcompat -Widentities -Wredundant-constraints -Wunused-packages -Wmissing-deriving-strategies
```
- `-Wcompat` enables warnings that will become defaults in future releases; fixing them eases GHC upgrades.
- Since GHC 9.8 (base 4.19) `head` and `tail` carry an `x-partial` warning category, surfaced by `-Wx-partial`; prefer fixing call sites to disabling the warning.
- `-Werror` in CI only, not in the published package description, so users with newer compilers are not broken by new warnings.

HLint:
```text
hlint src app test --report=hlint.html
hlint --default > .hlint.yaml      # generate a baseline, then prune ignores with reasons
```
Treat hints as suggestions; ignore specific hints per module with `{-# HLINT ignore "Use camelCase" #-}` only with a reason.

Formatting: choose one of Ormolu (no configuration) or Fourmolu (Ormolu fork with configuration in `fourmolu.yaml`) and enforce it:
```text
ormolu --mode check $(git ls-files '*.hs')
fourmolu --mode check src app test
```
Pin the formatter version in CI; formatter upgrades can reformat files and should land as their own change.

## 5. Testing

### Example tests with hspec
```haskell
-- test/Spec.hs: {-# OPTIONS_GHC -F -pgmF hspec-discover #-}
module Orders.CoreSpec (spec) where
import Test.Hspec
import Orders.Core

spec :: Spec
spec = describe "mkQty" $ do
  it "rejects zero" $ mkQty 0 `shouldSatisfy` isLeft
  it "accepts positive" $ mkQty 3 `shouldSatisfy` isRight
```
tasty groups hspec-style, HUnit, QuickCheck, hedgehog and golden tests (`tasty-golden`) under one runner with pattern selection (`-p '/mkQty/'`).

### Property tests with QuickCheck
```haskell
import Test.QuickCheck

prop_roundTrip :: Order -> Property
prop_roundTrip o = decode (encode o) === Just o

instance Arbitrary Order where
  arbitrary = Order <$> genId <*> (Qty <$> chooseInt (1, 10_000)) <*> chooseInt (0, 10^7)
  shrink = genericShrink
```
- Good properties: round-trips (parse/print, encode/decode), invariants preserved by every operation, equivalence with a simple reference model, and type-class laws (`Monoid`, `Functor`, `Ord` consistency with `Eq`).
- Use `quickcheck-classes` or `hedgehog-classes` style helpers to test laws for your instances.
- Control volume with `withMaxSuccess 1000` or `--quickcheck-tests`; record the seed (`--quickcheck-replay`) from failures in the bug report.

### hedgehog
hedgehog uses explicit generators (`Gen`) with integrated shrinking, so shrinking respects generator invariants without a separate `shrink` function. It also supports state-machine testing (`Command` values run with `executeSequential` or `executeParallel`) against a model, useful for caches, queues and protocol implementations. Prefer hedgehog when custom shrinking in QuickCheck becomes hard to keep consistent.

### Doctests and golden tests
Keep Haddock examples executable with a doctest runner; use golden tests for pretty-printers and code generators, reviewing golden diffs like code.

## 6. Security

- **Advisory database**: the Haskell Security Response Team maintains advisories at `haskell/security-advisories` (browsable at haskell.github.io/security-advisories). Compare the resolved plan (`cabal.project.freeze`, `plan.json` under `dist-newstyle/cache/`, or `stack.yaml.lock`) against it before release and on a schedule; record the index date checked.
- **Partial and unsafe functions**: grep for `head`, `tail`, `fromJust`, `!!`, `read`, `error`, `undefined`, `unsafePerformIO`, `unsafeCoerce`, `unsafeInterleaveIO`; each in production code needs a justification or a total replacement (`readMaybe`, `NonEmpty`, `lookup`).
- **Text encoding**: `Data.Text.Encoding.decodeUtf8` throws on invalid input; use `decodeUtf8'` (returns `Either`) or a lenient decoder where replacement is acceptable. File handles use the locale encoding by default; set `hSetEncoding` explicitly for protocols and files with a defined encoding.
- **Build-time code execution**: Template Haskell, quasi-quoters and `build-type: Custom` run arbitrary code during compilation; treat new dependencies with these as higher risk.
- **Deserialisation**: `Data.Binary`/`cereal` decoding of untrusted input must bound sizes; `read`-based parsing of untrusted input is slow and partial.
- **Process execution**: `System.Process.proc "git" ["log", userArg]`, never `shell` with interpolated input.

## 7. Release and upgrade

1. Build release binaries with the pinned GHC, `index-state` or snapshot, and `-O1` (the cabal default) unless benchmarks justify `-O2`.
2. Set production RTS defaults at link time: `ghc-options: -threaded -rtsopts "-with-rtsopts=-N -A16m"`; document each option and its measured effect.
3. For static Linux binaries, build in a musl-based environment (for example an Alpine container) and verify with `ldd`; test DNS and TLS behaviour, which differ under static linking.
4. GHC upgrade procedure: read the release notes and the GHC migration guide for each major version crossed; fix `-Wcompat` warnings first; build with `allow-newer` in a branch to find bound failures; run the full test and property suites; compare `+RTS -s` output on a representative workload for regressions.
5. Record `ghc --info`, `cabal --version` and the index state or snapshot in release notes.
