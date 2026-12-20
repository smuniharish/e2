# Versioning and Branching

## 1. Semantic versioning rules that matter in practice

A semantic version is MAJOR.MINOR.PATCH, optionally followed by a pre-release part after a hyphen and build metadata after a plus sign.

- It only means something relative to a **declared public interface**. Write down what is public: exported functions and types, HTTP endpoints and fields, CLI flags and exit codes, configuration keys, file and wire formats, database schemas exposed to others, supported platforms.
- Incompatible change to that interface: increment MAJOR, reset MINOR and PATCH.
- Backward-compatible new functionality, or a deprecation: increment MINOR, reset PATCH.
- Backward-compatible bug fix: increment PATCH.
- 0.y.z is initial development: no stability promise. Reaching 1.0.0 is a statement that the public interface is stable.
- A released version must never change. If a release is broken, publish a new version (and mark the broken one as withdrawn or yanked where the registry supports it).
- Numeric parts have no leading zeros.

### Precedence
- Compare MAJOR, MINOR, PATCH numerically (1.10.0 > 1.9.0).
- A pre-release has lower precedence than the associated release (1.0.0-rc.1 < 1.0.0).
- Pre-release identifiers are compared dot by dot: numeric identifiers numerically, alphanumeric ones lexically in ASCII order, numeric lower than alphanumeric, and a shorter set lower when all preceding identifiers are equal.
- Build metadata is ignored for precedence (1.0.0+sha.5 and 1.0.0+sha.9 have equal precedence). Do not publish two artefacts that differ only in build metadata to the same registry.

Executed check (Python 3.14) of a comparator against the canonical ordering example:

```python
import re
SEMVER = re.compile(
    r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)"
    r"(?:-((?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*))*))?"
    r"(?:\+([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?$")

def key(version):
    m = SEMVER.match(version)
    if not m:
        raise ValueError(f"not a semantic version: {version}")
    major, minor, patch, pre, _build = m.groups()
    core = (int(major), int(minor), int(patch))
    if pre is None:
        return core + ((1,),)
    ids = tuple((0, int(p), "") if p.isdigit() else (1, 0, p) for p in pre.split("."))
    return core + ((0,) + ids,)

ordered = ["1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-alpha.beta", "1.0.0-beta",
           "1.0.0-beta.2", "1.0.0-beta.11", "1.0.0-rc.1", "1.0.0"]
assert sorted(reversed(ordered), key=key) == ordered
assert key("1.0.0+build.5") == key("1.0.0")
assert key("2.0.0") > key("1.10.0") > key("1.9.0")
```
Invalid inputs such as 01.0.0, 1.0, 1.0.0-01 and v1.0.0 were also confirmed to raise. In real code prefer a maintained library for the ecosystem's version format; package managers (for example Python's or Maven's) have their own, different ordering rules.

### What counts as breaking - commonly missed cases
- Removing or renaming a field in a JSON response, even if "nobody uses it".
- Making an optional input required, or narrowing accepted values.
- Changing default values, error codes, exit codes, or ordering guarantees that clients rely on.
- Raising the minimum supported runtime, operating system or dependency major version.
- Changing serialised formats or file layouts that persist across upgrades.
Automate detection with API-diff tools for the language, schema diff for APIs (OpenAPI, protobuf breaking-change checks), and consumer contract tests.

## 2. Calendar and other schemes

- Calendar versions (for example 2026.12 or 26.12.1) communicate age and support window; pair them with explicit compatibility notes.
- Services deployed continuously often need only an immutable build id (commit SHA plus build number) and a deploy log; semantic versions are for their client libraries and APIs (often versioned in the URL or media type instead).
- Whatever scheme is used, it must be monotonic, unambiguous and machine-sortable.

## 3. Branching models

### Trunk-based development
- Everyone integrates small changes to trunk at least daily; branches live hours to a couple of days.
- Incomplete work is hidden behind feature flags or not wired in.
- Releases are cut from trunk (either directly or as a short-lived release branch that only receives cherry-picked fixes).
- Prerequisites: fast, reliable CI; reviewed small changes; flag management; a culture of fixing a broken trunk immediately.

### Release branches
- Cut a branch at a stabilisation point (for example release/1.4). Only fixes go in.
- **Fix on trunk first, then cherry-pick to the release branch.** Fixing only the branch loses the fix in the next release. Exceptions (the code no longer exists on trunk) are documented.
- Supported branches are listed with end-of-support dates. Every additional supported branch multiplies backport and test effort.

### Release trains
- A fixed schedule (for example every two weeks); whatever is ready and green boards the train.
- Works well with many contributing teams; reduces negotiation about release dates.
- Late features wait for the next train rather than delaying it.

### Hotfix flow
1. Reproduce on the released version; write a failing test.
2. Fix on trunk; review with the same rigour (hotfixes are a common source of new incidents).
3. Cherry-pick to the release branch; increment PATCH.
4. Build through the normal pipeline (no manual builds), with an expedited but staged rollout.
5. Record why the defect escaped (feed escape analysis).

## 4. Tags, changelogs and release notes

- Tag releases with annotated or signed tags that match the version exactly; protect tags from deletion and force-push.
- Keep a human-readable changelog grouped by type: Added, Changed, Deprecated, Removed, Fixed, Security. Newest first; each version dated.
- Collect entries at change time (a changelog fragment per pull request, or structured commit messages) so release notes are not reconstructed afterwards.
- Release notes are for consumers: impact, required actions, migration steps, known issues, upgrade order across components, and security advisories with identifiers.

## 5. Deprecation policy

1. Announce the deprecation in a MINOR release with the replacement and a removal date or version.
2. Emit runtime warnings or response headers where possible; measure remaining usage.
3. Remove only in a MAJOR release, after the stated window, once usage has been checked.
4. For services with many clients, consider supporting two API versions side by side for a defined period.

## 6. Monorepos and multiple artefacts

- Decide whether packages version independently (most flexible) or in lockstep (simpler for tightly coupled sets).
- Derive which packages changed from the dependency graph, not from directory names alone.
- Publish in dependency order and make the publish step idempotent so a partial failure can be resumed without republishing an existing version.
