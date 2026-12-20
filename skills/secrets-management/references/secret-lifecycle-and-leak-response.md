# Secret Lifecycle and Leak Response

Freshness: verify tool flags and provider features against current product documentation; last reviewed 2026-12.

## 1. Inventory template
Record one row per secret (not per value version):

| Field | Example | Why it matters |
|---|---|---|
| id | `payments-db-app-user` | Stable handle used in runbooks |
| type | database password / API key / signing key / TLS key / OAuth client secret | Determines rotation pattern |
| owner | team or on-call rotation | Who rotates and answers alerts |
| consumers | `payments-api`, `ledger-worker` | Who breaks on rotation |
| privilege | read-write on `payments` schema | Drives impact rating |
| store location | secret manager path, KMS key ARN | Where to rotate |
| delivery | CSI volume / SDK fetch / env var | Reload behaviour |
| rotation method | dual-credential / orchestrated single / manual | Runbook choice |
| last rotated / max age | 2026-11-02 / 90 days | Staleness alerting |
| issuer revocation path | provider console API, CA revocation | Leak response |
| exposure notes | also present in staging, vendor portal | Hidden copies |

Discovery sources: secret-manager listings, CI variable exports (names only), IaC variable definitions, Helm values, Kubernetes Secret names per namespace, cloud credential reports (access-key age), SaaS admin consoles, and repository scanning results.

## 2. Rotation patterns
### Dual-credential phased rotation (preferred)
1. Create credential B alongside active credential A (both valid).
2. Write B to the store as the new current version; keep A as previous.
3. Consumers refresh (file watch, lease renewal, rolling restart).
4. Watch authentication metrics: confirm no consumer still uses A (provider last-used timestamps help).
5. Revoke A. Record rotation time.
Works for: cloud access keys (two per user), many SaaS API keys, database users (alternate between two users), webhook signing secrets that accept two values during overlap.

### Orchestrated single-credential rotation
Use only when the backing service supports one active credential:
1. Generate pending value; store it as a pending version (not current).
2. Change the credential on the backing service.
3. Test authentication with the pending value.
4. Only on success promote pending to current and signal consumers.
5. On failure do not promote; recover through a separate admin path because the old value may already be invalid.
Make each step idempotent so retries after partial failure are safe.

### Keys used for encryption or signing
- Encryption keys: new data uses the new key version; old versions remain decrypt-only until data is re-wrapped or expires. With envelope encryption re-wrap DEKs under the new KEK version.
- Signing keys: publish the new public key before signing with it (key ID in JWT `kid` or JWKS), keep the old public key available for verification until all tokens or artifacts signed with it have expired.
- Compromised key: stop using it immediately, re-encrypt or re-sign affected material, verify, then destroy.

### Certificates
Automate issuance and renewal with short validity; alert at a fraction of remaining lifetime (for example at one third remaining) and on renewal failure. Keep private keys generated on the host or in KMS/HSM; never email or ticket them.

## 3. Scanning setup
Layered detection:
- **Developer machine**: pre-commit hook running a secret scanner on staged changes. Opt-in; cannot be the only control.
- **Server-side**: repository push protection where the host supports it, otherwise a required CI job on every pull request scanning the diff.
- **History**: one-time full-history scan when onboarding a repository; rescan after large imports.
- **Artifacts**: scan container images, packages, build logs and published static assets (front-end bundles often embed keys).
- **Runtime**: periodic search of log indices for secret patterns.

Typical commands (verify against the installed scanner version):
```bash
# scan git history of the repository in the current directory
gitleaks git --redact --report-format sarif --report-path gitleaks.sarif .
# scan a directory or build output without git history
gitleaks dir --redact dist/
# scan only verified-live findings across history
trufflehog git file://. --only-verified
```
Older gitleaks releases used `detect` and `protect`; from v8.19 they are deprecated in favour of `git`, `dir` and `stdin`, and the project now ships security fixes only, so re-evaluate the scanner choice periodically.
Triage rules: a finding is a true positive if the value is a real credential for any environment. Fake test values should look obviously fake (for example `test-key-not-real`) and be allowlisted by exact value or fingerprint, not by directory.

## 4. Leak playbook
Trigger: a scanner alert, provider notification, public repository report or suspicious usage.

1. **Declare and assign**: open an incident record; name a responder and the secret owner.
2. **Revoke or disable** the credential at the issuer immediately if it reached any location outside the intended trust boundary (public repository, ticket, chat, log index with broad access, third party). Do not wait for root cause.
3. **Issue replacement** through the normal rotation path and confirm consumers recovered.
4. **Assess use**: query issuer audit logs from the earliest possible exposure time (commit timestamp, log timestamp) to now for calls from unknown IPs, user agents, regions or unusual APIs. Preserve the logs.
5. **Scope blast radius**: list what the credential could access; check for persistence an attacker could have created (new users, keys, roles, webhooks, OAuth grants, deploy keys).
6. **Escalate** to `security-incident-response` if any unexplained use or persistence is found, or if personal or regulated data was reachable.
7. **Clean up**: remove from source history if policy requires, purge caches, delete log entries per retention policy, and invalidate build caches containing the value.
8. **Fix root cause**: why was the secret where it leaked (missing ignore rule, debug logging, copy into a ticket)? Add the control that prevents recurrence (scanner rule, typed secret wrapper, workload identity).
9. **Record** timeline, revocation time and lessons learned.

## 5. Per-type revocation notes
| Secret type | Containment action | Check for persistence |
|---|---|---|
| Cloud access key | Deactivate key, then delete after replacement | New IAM users, keys, roles, trust policies, login profiles |
| CI token or deploy key | Revoke token; rotate any secrets the pipeline could read | Modified workflows, new runners, new deploy keys |
| Package registry publish token | Revoke; check recently published versions | Unexpected versions, changed maintainers |
| OAuth client secret | Rotate secret; revoke refresh tokens issued by the client if feasible | New redirect URIs, new scopes |
| Database password | Change password or drop user; kill active sessions | New users, grants, triggers, scheduled jobs |
| TLS private key | Reissue certificate with new key; revoke old certificate | Mis-issued certificates in transparency logs |
| Signing key (artifacts, tokens) | Stop signing, rotate, publish revocation; shorten token lifetimes | Artifacts or tokens signed during exposure window |
| Webhook signing secret | Rotate on both sides | Forged events accepted during window |

## 6. Keeping secrets out of logs and state
- Wrap secrets in a type whose string and debug representations are masked; serialize only at the call site that needs the raw value.
- Disable request and response body logging for authentication endpoints; never log full headers.
- Mark IaC outputs sensitive (this hides display only; values still land in state) and keep state in an encrypted backend with access limited to the pipeline role and a small admin group. Where the tool supports it, use ephemeral resources and write-only arguments (Terraform 1.10/1.11 and later) so generated or fetched secrets never enter plan or state files; better still, let workloads read the secret directly.
- In CI, register dynamic values as masked, avoid `set -x` around secret use, and never echo secrets for debugging.
- Ensure crash reporters and APM agents scrub configured secret fields and environment variables.

## 7. Store availability and break-glass
- Run the secret store with redundancy matching the most demanding consumer's recovery objectives.
- Clients cache last known good values in memory with a bounded TTL so a short store outage does not stop running services.
- Keep break-glass credentials sealed (split custody, hardware token or offline), alert on every use, and rotate after each use.
- Test restore of the store from backup and test that unseal or root recovery material is retrievable by the documented custodians.
