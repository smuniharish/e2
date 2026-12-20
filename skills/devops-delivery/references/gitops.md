# GitOps

Operating deployments by declaring desired state in Git and letting in-environment agents reconcile reality to it.

Freshness: verify controller features (Argo CD, Flux and others) against their current documentation; last reviewed 2026-12.

## 1. Principles
1. **Desired state as data**: workloads, configuration and policies for the environment are written as declarations, not scripts.
2. **History you can trust**: that desired state lives in Git (or another versioned store); every change is a reviewed commit with author and history.
3. **Agents fetch, CI does not push**: agents running in or near the target environment pull desired state; CI never holds production credentials.
4. **Constant comparison**: agents compare actual to desired state, correct differences and report drift and health.

Consequences: Git becomes the change and audit log; rollback is a revert commit; cluster credentials stay inside the environment; manual `kubectl edit` changes are overwritten or flagged.

## 2. Push CI/CD vs pull GitOps
| Aspect | Push (CI deploys) | Pull (GitOps agent) |
|---|---|---|
| Credentials | CI holds deploy credentials for each environment | Agent in each environment has local credentials; CI only writes to Git |
| Drift | Not detected after deploy | Detected continuously; optionally auto-corrected |
| Audit | Pipeline logs | Git history plus agent events |
| Non-Kubernetes targets | Natural fit | Needs a reconciler for that target |
| Imperative steps (migrations) | Easy to script | Need hooks/jobs or a separate pipeline step |
Many organisations combine them: CI builds, tests and signs the artefact, then opens a PR or commit updating the desired state; the agent applies it.

## 3. Repository structure
Separate application source from environment configuration so that config changes do not trigger builds and access can differ.
```text
platform-config/
  apps/
    orders/
      base/                 kustomization.yaml deployment.yaml service.yaml hpa.yaml pdb.yaml
      overlays/
        dev/                kustomization.yaml (image digest, replicas, config)
        staging/
        prod/
  clusters/
    prod-eu-1/              which apps and overlays this cluster runs
    prod-us-1/
```
Overlay pinning a digest:
```yaml
# apps/orders/overlays/prod/kustomization.yaml
apiVersion: kustomize.config.k8s.io/v1beta1
kind: Kustomization
resources:
  - ../../base
images:
  - name: registry.example.com/orders
    digest: sha256:<digest>
patches:
  - path: replicas.yaml
```
Avoid one long-lived Git branch per environment; merges between environment branches carry unrelated changes and diverge. Prefer directories or overlays per environment on a single main branch.

## 4. Promotion between environments
1. CI builds and signs the image, then commits the new digest to the dev overlay (automatically).
2. After dev checks pass, an automated job or bot opens a PR changing the staging overlay to the same digest.
3. Production promotion is a PR to the prod overlay requiring approval from code owners; policy checks verify the digest was previously deployed to staging and passed gates.
4. For multiple production clusters or regions, promote in waves (one cluster first, then the rest) with bake time between.
5. Rollback: revert the promotion commit; the agent reconciles to the previous digest.
Record which digest is in which environment from Git, not from manual notes.

## 5. Reconciliation and drift
- Sync policies: manual sync (agent shows diff, human syncs), automated sync, automated sync with self-heal (reverts out-of-band changes), and pruning (deletes resources removed from Git).
- Enable pruning carefully: a mistaken deletion in Git deletes production resources. Protect critical resources with annotations that prevent pruning or deletion where the controller supports it, and require review for removals.
- Fields managed by other controllers (HPA-managed replicas, injected sidecars, defaulted fields) cause perpetual diffs; omit them from manifests or configure the agent to ignore those fields.
- Drift alerts: an application that is out of sync for longer than a threshold, or health degraded after sync, should alert the owning team.
- Break-glass: during an incident an operator may change the live state; the follow-up must commit the change or revert it, and self-heal may need to be paused explicitly and visibly.

## 6. Secrets handling
Never commit plaintext secrets. Options:
| Approach | How | Trade-off |
|---|---|---|
| External secret operator | Git holds a reference (store, path, key); operator fetches from the secret manager and creates a Kubernetes Secret | Secret manager is the source of truth; rotation central; needs operator and identity setup |
| Encrypted secrets in Git (for example SOPS with a cloud KMS, or sealed secrets) | Ciphertext committed; decrypted in cluster by a controller holding the key | Git history keeps ciphertext forever; key rotation and re-encryption needed |
| CSI secret store driver | Secrets mounted from the manager at pod start | No Kubernetes Secret object if not synced; app reads files |
Whichever approach: restrict who can read Secrets in the cluster, rotate on exposure, and keep decryption keys out of CI.

## 7. Ordering, hooks and dependencies
- Use the controller's ordering features (sync waves, dependencies between kustomizations) to create namespaces, CRDs and operators before resources that need them.
- Database migrations: run as a Job before the new version rolls out (pre-sync hook) only if the migration is backward compatible with the running version; otherwise follow expand/contract over several releases.
- Health checks: the agent should report degraded when a rollout stalls; connect this to deployment notifications.

## 8. Security of the GitOps system
- The config repository is production access: protect main, require reviews, signed commits where feasible, and CODEOWNERS per app and environment.
- Agent permissions scoped to the namespaces and resource kinds it manages; separate agents or projects per tenant.
- Verify image signatures at admission so a compromised Git commit cannot deploy an unsigned image.
- Monitor the agent itself (sync errors, reconciliation lag, controller health).

## 9. Verification checklist
- [ ] Every environment's desired state is in Git; no unmanaged resources in managed namespaces.
- [ ] Promotion is a reviewed commit referencing an immutable digest.
- [ ] Drift detection enabled with alerts; self-heal and prune choices documented per environment.
- [ ] No plaintext secrets in any repository history; secret approach documented.
- [ ] Rollback by revert rehearsed and timed.
- [ ] Agent RBAC least-privilege; config repo protected.
