# CI/CD pipeline design

Implementation guidance for pipelines that build once, verify progressively and promote the same artefact to production with controlled exposure.

Freshness: verify CI product syntax and features against current vendor documentation; last reviewed 2026-12.

## 1. Reference pipeline
```text
commit/PR
  -> fast checks (< 10 min): format, lint, type check, unit tests, secret scan, dependency audit
  -> build once: compile, package image, SBOM, provenance attestation, sign; push by digest
  -> integration stage: contract tests, component tests with real dependencies in containers
merge to main
  -> deploy digest to dev/test (automatic) -> smoke + end-to-end subset
  -> deploy digest to staging (automatic) -> performance/regression checks, migration rehearsal
  -> production (approval or automated policy) -> progressive exposure with SLO gates
  -> post-deploy verification -> record deployment event (commit, digest, environment, time)
```
Principles:
- **Build once, deploy many.** The artefact (image digest, package checksum) tested in staging is byte-identical to what runs in production. Environment differences come only from configuration and secrets injected at deploy time.
- **Fail fast.** Order stages by cost and probability of failure; cheapest, most likely failures first. Parallelise independent checks.
- **Trunk-based flow.** Short-lived branches, small changes, main always releasable; incomplete features hidden behind flags.
- **Pipeline as code.** Versioned, reviewed, reusable templates; changes to the pipeline go through the same review as application code.
- **Environment parity.** Same deployment mechanism, same artefact, same infrastructure code with different parameters; differences (data volume, scale, third-party sandboxes) are documented as known gaps.

## 2. Caching and speed
| Technique | Effect | Caveat |
|---|---|---|
| Dependency cache keyed by lockfile hash | Avoids re-downloading packages | Key must include OS/arch and tool version |
| Container layer cache (registry or CI cache backend) | Reuses unchanged layers | Never cache layers containing secrets |
| Test sharding / parallel jobs | Cuts wall time | Needs deterministic, isolated tests |
| Affected-only builds in monorepos | Skips unchanged components | Dependency graph must be accurate; run full builds periodically |
| Remote build cache (Bazel, Gradle, Nx, Turborepo) | Reuses outputs across machines | Hermetic builds required for correctness |
Track pipeline duration p50/p90 and the flaky test rate; quarantine flaky tests with an owner and deadline rather than retrying silently.

## 3. Artefact promotion
- Identify artefacts by immutable digest; tags such as `v1.4.2` or the commit SHA are references, the digest is the identity.
- Promotion records: which digest, which environment, which approver or policy, which checks passed. Promotion changes environment configuration (for example a GitOps manifest), not the artefact.
- Verify signature and provenance at deploy or admission time; reject artefacts not built by the trusted pipeline.
- Retain artefacts and their metadata long enough to redeploy or investigate previous releases.

## 4. Pipeline security
- Separate identities per stage: build identity cannot deploy; production deploy identity is only available to the protected production job.
- Use short-lived federated credentials (OIDC from the CI provider to the cloud) instead of stored long-lived keys.
- Pin third-party CI actions/plugins to full commit SHAs or verified versions; review their permissions.
- Pull requests from forks must not receive secrets or run on privileged runners.
- Ephemeral, isolated runners for builds of untrusted code; no shared mutable caches between trust levels.
- Protected branches and required reviews for pipeline definitions and deployment configuration.

## 5. Deployment strategies
| Strategy | How | Rollback | Cost | Best for | Watch out |
|---|---|---|---|---|---|
| Rolling | Replace instances gradually | Roll forward or re-deploy previous version | Low | Stateless, backward-compatible changes | Mixed versions serve traffic simultaneously |
| Blue/green | Stand up full new environment, switch traffic | Switch back instantly while old env exists | Double capacity during switch | Fast, clean cutover; easy rollback | Shared database must support both versions; long-lived connections |
| Canary | Send small share of traffic to new version, compare with baseline | Route traffic back to stable | Low-moderate | High-traffic services with good metrics | Low traffic makes statistics weak; needs automated analysis |
| Progressive delivery | Canary steps automated with metric gates, often per region/cell | Automatic abort | Moderate (tooling) | Many deploys per day, large fleets | Gate quality depends on SLIs and thresholds |
| Feature flags | Deploy dark, release by toggling for cohorts | Toggle off | Low per change; flag debt over time | Decoupling deploy from release, experiments | Flag sprawl, untested combinations, config as new risk |
| Recreate | Stop old, start new | Re-deploy old | Lowest | Non-critical, incompatible versions | Downtime |

Canary analysis checklist:
- Compare canary against a concurrently running baseline of the old version with similar traffic, not against historical data alone.
- Metrics: error rate, latency percentiles, saturation, plus business signals (checkout success) where available.
- Minimum sample size and duration per step; longer bake for changes with delayed effects (caches, batch jobs, daily cycles).
- Exposure steps ordered by blast radius: internal users -> one cell/zone/region -> wider; increase bake time as exposure grows.
- Automatic halt on regression; human decision to resume.

## 6. Database and schema changes
Use expand/contract so every intermediate state works with both old and new code:
1. Expand: add new nullable column/table/index (online where the engine supports it); deploy.
2. Deploy code that writes both old and new, reads old.
3. Backfill in batches with throttling; verify.
4. Switch reads to new; deploy.
5. Stop writing old; deploy.
6. Contract: drop old column after a safety window and backup.
Never couple a destructive migration with the code change that depends on it; rollback of code must remain possible.

## 7. Feature flag hygiene
- Each flag has an owner, purpose (release, experiment, ops kill switch, permission) and expiry date.
- Default values safe if the flag service is unreachable; evaluate locally with cached rules.
- Flag changes are audited and, for high-impact flags, progressively rolled out like code.
- Remove release flags after full rollout; track flag count as debt.
- Test the on and off paths that are reachable in production.

## 8. Emergency changes
- Same pipeline, shorter bake times, never skipped verification of artefact identity.
- Pre-approved hotfix path documented; post-incident review of why it was needed.
- Rollback first when the previous version is known good and data is compatible; roll forward when rollback is unsafe.

## 9. Delivery metrics instrumentation
- Emit deployment events (service, version/digest, environment, start/end, result) from the pipeline.
- Link incidents to the deployment that caused them to compute change fail rate, deployment rework rate and failed deployment recovery time.
- Lead time = first commit (or merge) timestamp to production deployment timestamp per change.
- Report distributions over time for teams' own improvement, not for ranking.

## 10. Pipeline review checklist
- [ ] Artefact built once, signed, promoted by digest.
- [ ] Fast feedback under the agreed time budget; flaky tests tracked.
- [ ] Least-privilege, short-lived credentials per stage; fork PRs isolated.
- [ ] Third-party actions pinned.
- [ ] Deployment strategy matches risk; automated health gates and halt.
- [ ] Schema changes follow expand/contract.
- [ ] Rollback or roll-forward procedure tested in the last quarter.
- [ ] Deployment events recorded for metrics and audit.
