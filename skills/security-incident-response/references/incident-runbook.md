# Incident Runbook

Use with the incident response plan of your organisation. Commands and console paths are examples; verify against current provider documentation. Freshness: last reviewed 2026-12.

## 1. First-hour checklist
- [ ] Incident record opened; id assigned; timeline started (UTC timestamps).
- [ ] Incident commander named; scribe named; technical lead named.
- [ ] Initial severity set with one-sentence justification.
- [ ] Out-of-band channel opened if collaboration or identity systems may be affected.
- [ ] Initial facts captured: detection source, affected identities and assets, earliest known malicious timestamp.
- [ ] Volatile evidence captured where safe (process list, connections, memory if tooling available, container state).
- [ ] Relevant logs exported and hashed (control-plane audit, identity provider sign-ins, application and access logs) covering at least the suspected window plus margin.
- [ ] Immediate containment decision made and recorded (what, why, by whom).
- [ ] Legal and privacy notified if personal, customer or regulated data may be involved.
- [ ] Next update time set and communicated.

## 2. Scenario playbooks
### 2.1 Leaked or misused credential
1. Identify the credential type, owner, privileges and the earliest possible exposure time.
2. Revoke or deactivate; issue replacement through normal rotation.
3. Pull issuer audit logs from exposure time to now; list every action by that credential, source IPs and user agents.
4. Enumerate persistence: new users, keys, roles, trust changes, OAuth grants, deploy keys, webhooks, scheduled functions.
5. Remove persistence; revoke active sessions for affected principals.
6. Assess data accessed; hand to legal and privacy if sensitive.
7. Root cause: how did it leak? Fix the path.

### 2.2 Cloud account compromise
1. Contain identities: disable suspicious principals; apply a session-revocation deny for affected roles; enforce MFA re-registration for affected humans.
2. Preserve: export audit logs to the forensic account; snapshot affected volumes; record resource configurations.
3. Hunt: technique-based queries for discovery, credential creation, logging tampering, unusual regions, compute launches, snapshot or image sharing, storage policy changes.
4. Eradicate: delete attacker-created resources (after evidence capture), restore guardrails and logging, rotate all credentials reachable from the compromised scope.
5. Recover: redeploy workloads from IaC and trusted images; verify guardrails.
6. Monitor heightened for at least the expected re-entry window.

### 2.3 Web application compromise
1. Confirm via logs: exploit requests, web shells, unexpected outbound connections, modified files.
2. Contain: block exploit pattern at the edge, take the affected instance out of rotation, preserve its disk and memory.
3. Scope: other instances with the same vulnerability, credentials available to the application (database, secret store, cloud role) and their use.
4. Eradicate: patch, rebuild from a trusted image, rotate application credentials, invalidate user sessions if session material may be compromised.
5. Recover: canary release; enhanced monitoring for exploit patterns.

### 2.4 Ransomware or destructive activity
1. Contain spread first: isolate affected network segments and hosts; disable compromised accounts, especially administrative ones; protect backup systems (verify they are isolated and immutable).
2. Preserve evidence of initial access and the encryptor where possible.
3. Engage legal, executive leadership and, where appropriate, external specialists and law enforcement; payment decisions are executive and legal matters.
4. Recover from known-good, verified backups into clean environments; reset credentials domain-wide or tenant-wide as warranted.
5. Validate integrity before reconnecting.

### 2.5 Third-party or supplier breach
1. Determine what data, access and integrations the supplier holds.
2. Rotate shared credentials and tokens; review supplier access logs.
3. Assess whether your customers' data is affected; engage legal.
4. Track supplier remediation and statements.

## 3. Evidence handling
- Collect from the most volatile to the least volatile (memory, network state, running processes, disks, logs, backups).
- Hash every artefact on collection (SHA-256) and record hash, collector, time, method and storage location.
- Store in a dedicated location with write-once or object-lock retention and access restricted to responders.
- Work on copies, never originals; record every transfer.
- Keep a clean separation between investigation notes (may be privileged under counsel's direction) and operational chat.
- Define retention with legal; destroy at the end of retention.

## 4. Communication templates
Internal status update:
```text
[SIR-2026-017] SEV2 update 3 - 2026-12-18 12:00 UTC
Current status: containment complete for known scope; eradication in progress.
What we know: <facts with confidence level>.
What we do not yet know: <open questions>.
Actions since last update: <list>.
Next steps and owners: <list>.
Next update: 14:00 UTC.
Do not share outside this channel. Media or customer enquiries -> communications lead.
```
Executive briefing points: business impact, customer impact, data impact (confirmed vs possible), legal and regulatory clock status (from counsel), decisions needed now, next update time.

External statements are drafted by communications and approved by legal; engineering supplies verified facts only.

## 5. Post-incident review template
```markdown
# Post-incident review: SIR-2026-017
## Summary
## Impact (customers, data, duration, cost)
## Timeline (detection, key decisions, containment, recovery)
## Adversary behaviour (techniques observed, initial access, persistence, objectives)
## Root and contributing causes (technical, process, organisational)
## Detection and response analysis (time to detect, time to contain, what helped, what hindered)
## What went well
## Actions (owner, due date, tracking link) - prevent, detect, respond
```
Review metrics to track across incidents: time to detect, time to contain, time to recover, recurrence of the same technique, and percentage of review actions completed on time.
