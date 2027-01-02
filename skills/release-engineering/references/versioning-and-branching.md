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

## 7. Commit messages and automated versioning

**Message shape** (repository conventions take precedence where they exist):

```
type(scope)!: imperative summary of about 50 characters, no full stop

Why the change is needed: the problem in the present tense, the reasoning,
and alternatives considered. The diff shows what changed; the body explains why.

BREAKING CHANGE: what breaks and how to migrate
Refs: #123
```

- **Subject:** a type (`feat`, `fix`, and others the project defines such as `docs`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`), an optional scope naming the area, and an imperative summary ("add retry to upload", not "added" or "adds").
- **Body:** why, not a line-by-line restatement of the diff.
- **Footers** in trailer format (`Token: value`): `BREAKING CHANGE:` with migration notes, issue references, co-author trailers.

**Mapping to versions** under the Conventional Commits convention with semantic versioning:

| Commits since last release include | Version bump |
|---|---|
| `BREAKING CHANGE:` footer or `!` after type or scope | MAJOR |
| `feat` | MINOR |
| `fix` | PATCH |
| Only other types | No release required by the convention (the project may still choose to release) |

**Changelog generation:** release tooling reads commits since the last tag, groups `feat` under Added, `fix` under Fixed and breaking changes under a prominent Breaking section with migration notes, then proposes the version. Review the generated notes before release: commit subjects are written for developers and may need rewording for consumers (section 4). A squash-merge workflow must keep the convention in the squashed commit message.

**Should:** lint commit messages (or pull request titles in squash workflows) in CI when versions are computed from them, because one mistyped type silently changes the version.

## 8. Branch names

**Default format** (override with the repository's documented convention when one exists; check contributing guides, existing branch names and CI rules first):

```
<type>/<short-description>[-<issue-id>]
feature/upload-retry-482   fix/null-invoice-total   release/1.4   hotfix/1.4.1
```

- Lower case, words separated by hyphens, types from a short agreed list (`feature`, `fix`, `hotfix`, `release`, `docs`, `chore`).
- Allowed characters: letters, digits, `-`, `.`, `/` as a separator. Git also forbids, among others: `..`; a component starting with `.` or ending with `.lock`; a trailing `/` or `.`; spaces, control characters and `~ ^ : ? * [ \`; the sequence `@{`; and the name `@`.
- **Automated validation:** `git check-ref-format --branch "<name>"` rejects invalid names; add a pattern check for the local convention in a hook or CI.
- **Detect the trunk before branching:** read the remote's default branch (for example `git remote show origin` or the symbolic ref `refs/remotes/origin/HEAD`) rather than assuming `main` or `master`, fetch, and branch from the up-to-date remote trunk.

## 9. Completing a development branch

Applies to people and agents finishing work on a branch.

1. **Run the full test suite** (and the project's lint and build) on the branch, rebased on or merged with the current base. Offer integration only when it passes; if it fails, report the failures and stop.
2. **Confirm the base branch** the work should go into (the detected trunk or a named release branch).
3. **Present the integration options** and wait for an explicit choice:
   - merge locally into the base branch;
   - push the branch and open a pull request;
   - keep the branch as it is for later.
   Agents merge, push or open pull requests only after the person chooses that option.
4. **Discard only on explicit request,** after showing what would be lost (unpushed commits, uncommitted changes) and getting confirmation.
5. **Clean up worktrees by ownership:** remove (`git worktree remove`) only worktrees this workflow created, after their changes are integrated or deliberately discarded, then `git worktree prune`. Leave worktrees created by the person, other tools or other agents untouched, and never delete a locked worktree.
6. **Report** the final state: branch, commits, where it went, test results and anything left behind.
