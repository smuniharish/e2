# Lockfile, Updates, Vulnerabilities and Licences

Freshness: verify against current package manager and update tool documentation; last reviewed 2026-12.

## 1. Lockfile hygiene
| Ecosystem | Lockfile | Frozen install | Integrity |
|---|---|---|---|
| npm | `package-lock.json` | `npm ci` | `integrity` hashes in lockfile |
| pnpm | `pnpm-lock.yaml` | `pnpm install --frozen-lockfile` | Hashes in lockfile |
| Yarn (Berry) | `yarn.lock` | `yarn install --immutable` | Checksums |
| pip | `requirements.txt` from a compiler | `pip install --require-hashes -r requirements.txt` | `--hash` per line |
| uv | `uv.lock` | `uv sync --locked` | Hashes in lockfile |
| Poetry | `poetry.lock` | `poetry check --lock` then `poetry sync` (Poetry 2.x; older releases used `poetry install --sync`) | Hashes in lockfile |
| Cargo | `Cargo.lock` | `cargo build --locked` | Checksums |
| Go | `go.sum` | `go mod download` then `go mod verify` | Checksum database |
| Gradle | `gradle.lockfile` (dependency locking) and `gradle/verification-metadata.xml` | `--write-locks` once, then locked builds; dependency verification enabled | `verification-metadata.xml` checksums or signatures |
| Maven | No native lockfile | Pin exact versions (including transitives via `dependencyManagement`) and enforce with build rules | Repository checksums; checksum policy set to fail |
| NuGet | `packages.lock.json` | `dotnet restore --locked-mode` | Content hashes |

Rules:
- Commit lockfiles for applications, services and CLIs. For libraries, commit them for CI reproducibility even though consumers resolve their own.
- One package manager per project; fail CI if a different lockfile appears.
- Review lockfile diffs: unexpected new packages, registry URL changes, or version jumps unrelated to the manifest change are red flags.
- Regenerate only in dedicated changes; do not mix wholesale regeneration with feature work.
- Configure registries explicitly; scope private packages to prevent dependency confusion.
- Disable lifecycle install scripts by default where supported (for example `ignore-scripts=true` with explicit allow-lists; pnpm 10 and later already skip dependency lifecycle scripts unless the package is allow-listed) and review packages that require them.

## 2. Update policy tiers
| Tier | Trigger | Cadence | Gate |
|---|---|---|---|
| Emergency | Known-exploited or critical reachable vulnerability | Same day to days, per vulnerability SLA | Tests plus expedited review |
| Security | Advisory with fix available | Within vulnerability SLA | Tests plus review |
| Routine | Patch and minor releases | Weekly or biweekly, grouped | Tests green; spot-check changelog |
| Major | Breaking release | Planned per quarter | Migration plan, changelog review, staged rollout |
| Runtime/framework end of life | End-of-life date within 6-12 months | Roadmapped | Upgrade project with owner |

Practices:
- Group low-risk updates to reduce review load; keep majors separate.
- Apply a minimum release age (for example several days) for routine updates to reduce exposure to hijacked releases; security fixes may bypass with review.
- Auto-merge only for low-risk groups with strong test coverage, never for packages with install scripts or new maintainers.
- Use `latest-compatible-dependencies` to select versions compatible with supported runtimes.

## 3. Vulnerability response procedure
1. **Confirm presence**: is the affected version in the resolved graph (lockfile), and in which artifacts and deployments?
2. **Assess**: severity, known exploitation, exposure of the affected service, and reachability of the vulnerable function (call-graph tools or manual analysis; record evidence).
3. **Choose action**:
   - Upgrade direct dependency to fixed version.
   - Transitive: upgrade the parent; if unavailable, override (`overrides` in npm, `resolutions` in Yarn, `pnpm.overrides`, constraints files in pip, `[patch]` in Cargo, `replace` in Go) and track removal.
   - No fix: mitigate (disable feature, validate inputs, network restriction), or replace the dependency.
   - Not affected: record a justification (for example vulnerable code not present or not reachable) so scanners and auditors can see the reasoning.
4. **Verify**: rebuild, rescan, run tests, confirm deployed artifacts contain the fixed version.
5. **Record**: advisory id, decision, owner, dates; exceptions carry an expiry.
Coordinate cross-service tracking and SLAs through `vulnerability-management`.

## 4. Licence checks
Example policy categories (organisation and counsel define the actual lists):
| Category | Examples | Default action |
|---|---|---|
| Permissive | MIT, BSD-2/3-Clause, Apache-2.0, ISC | Allow; keep notices |
| Weak copyleft | LGPL, MPL-2.0, EPL | Allow with conditions (linking, file-level obligations); review for distribution |
| Strong copyleft | GPL, AGPL | Review required; AGPL especially for network services |
| Non-open or restrictive | Source-available with use restrictions, no licence | Deny pending legal review |
| Unknown or custom | Missing or non-standard licence text | Block until identified |

Procedure:
- Generate an inventory with SPDX identifiers for the full transitive graph (SBOM tools produce this).
- Gate CI on denied and unknown categories; allow documented exceptions.
- Bundle required notices and attribution in distributed artifacts.
- Re-check on upgrades: licences can change between versions.
- Interpretation of obligations is a legal question; engineering supplies accurate inventory.

## 5. Pruning and health
- Detect unused dependencies with ecosystem tools (import analysis, `depcheck`-style tools, `cargo udeps`-style tools, `go mod tidy`).
- Deduplicate multiple versions of the same package where possible.
- Flag packages with no release in a long period, archived repositories, single maintainer with recent ownership transfer, or deprecated notices.
- For each flagged package: keep (with rationale), replace, vendor with ownership, or remove.
- Track runtime and framework end-of-life dates and plan upgrades before they lapse.
