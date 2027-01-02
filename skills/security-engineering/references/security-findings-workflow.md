# Security findings workflow

Load this reference when producing, triaging, fixing, verifying or publishing security findings: a code or repository scan, a single reported issue, an attack-path analysis, a hardening proposal, a repository security policy or a public advisory. It keeps evidence, assumptions and decisions separate so that a finding can be checked by someone who did not produce it. Deep testing technique belongs to `security-testing`, vulnerability intake and SLAs to `vulnerability-management`, code-level review to `secure-code-review`, and threat enumeration to `threat-modeling`; this file defines the records they share.

## 1. Plan by mode and keep the plan honest

Security work runs in different modes with different limits. State the mode at the start:

| Mode | Allowed actions | Output |
| --- | --- | --- |
| Design review or planning | Read documents and code; no execution | Threats, required controls, open questions |
| Static review or scan | Read code and configuration; run read-only analysers | Findings with proof gaps |
| Dynamic validation | Execute against an authorised, isolated target only | Reproduced or disproved findings |
| Remediation | Change code in an agreed scope | Patch, tests and verification record |
| Alert triage | Read alert data and related context | Disposition per alert, escalations |

- Review third-party frameworks and libraries in isolation from the application first (what the framework guarantees by default and what it leaves to the caller), then review how the application uses them.
- **Plan drift.** At each checkpoint compare what was done with the plan: targets added or skipped, mode changes (for example static review turning into execution), tools that could not run. Record the drift and get approval before widening scope or moving to a mode with more authority.
- **Alert-triage boundaries.** Triage classifies and escalates; it does not contain, remediate, contact attackers, or change production unless the incident process authorises it. Anything suggesting an active compromise goes to `security-incident-response` immediately, with the evidence preserved and unaltered.

## 2. Scan scope and report

- **Bind the scan to a target**: repository and exact commit, build or image digest, configuration, environment and the in-scope and out-of-scope paths. Findings from a different revision are not findings for this one until re-checked.
- **Multi-pass review**: the first pass maps entry points, trust boundaries and sensitive sinks; later passes follow data flows and controls. Carry findings and open questions forward into each pass so they are re-checked rather than rediscovered. Stop when a full pass produces no new finding or open question, or when the agreed time or budget is reached, and record which rule stopped it.
- **Report completeness**: distinguish "completed, zero findings" from "incomplete" (time limit, tool failure, unreadable or generated code, missing build). List what was not examined and why.
- **Per-finding validation**: state for each finding how it was validated: static reasoning, tool output, or an executed test against the target. Keep the artefact (trace, request and response, test case).

## 3. Finding record

| Field | Content |
| --- | --- |
| Id and title | Stable id; title names the weakness and the asset |
| Entry point | Where attacker-controlled input enters (route, message, file, CLI argument) |
| Root control | The file and line where the missing or faulty control should be enforced |
| Path | Steps from entry point to impact, each marked supported by evidence or assumed |
| Counterevidence | Controls, configuration or conditions found that may block the path, and whether they were ruled out |
| Reachability assumptions | Deployment, authentication state, feature flags or configuration the finding relies on |
| Instances | Every location sharing the same root cause, grouped under one finding rather than reported separately |
| Evidence | Code excerpts, tool output, executed test results, with provenance (who or what produced it, at which revision) |
| Proof gaps | What has not been shown, stated explicitly (for example "not executed; input reachability from the public route not confirmed") |
| Impact, likelihood, policy decision | See section 5 |

## 4. Triage outcomes

Each claim ends in one of three states, with its provenance:

- **Confirmed**: the path is supported end to end by evidence, with no unrefuted counterevidence.
- **Disproved**: evidence shows a blocking control or an unreachable path; record the evidence so the claim is not re-raised.
- **Unresolved**: neither; name the smallest fact that would settle it (for example "whether the reverse proxy strips this header in production") and who can supply it (service owner, platform team, reporter).

Never promote an unresolved finding to confirmed because it looks plausible, and never close it as disproved because it could not be reproduced quickly.

## 5. Attack-path record and rating

For a multi-step attack, record the attacker (capability, position, privileges), entry point, each step with the control it must bypass, prerequisites, counterevidence and the final impact. Label every step without supporting evidence as an assumption.

Rate **impact** (what the attacker gains) and **likelihood** (how feasible the path is, given prerequisites and assumptions) separately, and record the **policy decision** (fix now, fix by date, accept, monitor) as a third, separate item made by the accountable owner. A high-impact finding with weak likelihood evidence is reported as such, not downgraded silently.

## 6. Remediation

1. Confirm the finding is still present at the target revision. If the code is already safe, the outcome is "no change" with the evidence.
2. Fix at the shared enforcement boundary (the validator, authorisation layer, encoder or query builder all callers use) with the smallest change that closes the root cause, rather than patching each instance.
3. Before verification, challenge the patch: look for sibling paths that bypass the new control (other routes, alternative encodings, batch or admin interfaces), and for legitimate inputs the change now rejects.
4. Add a regression test that fails on the old code and passes on the new.
5. State the verification mode (executed test or static reasoning). High-impact fixes get independent review by someone other than the author.
6. Treat code changes and deployment as separate authorisations.

## 7. Fix verification

Run two separate checks and record each outcome explicitly (pass, fail, not run):

- **Exploit path**: the original reproduction or attack path, plus the sibling variants from section 6, now fails.
- **Legitimate behaviour**: representative valid requests, including edge cases near the boundary, still succeed.

A status of "verified" requires both to pass by executed test, or by static reasoning with no remaining proof gap. Any proof gap keeps the status at "fixed, not verified" with the gap stated.

## 8. Hardening options

When a finding or pattern suggests a systemic fix, compare options in one table: local fix per instance, shared library or middleware control, platform or architectural change. For each option record residual risk, who owns the control afterwards, migration cost and disruption, time to protection, and how it will be verified. Name the evidence that would change the recommendation (for example "if more than three services bypass the gateway, prefer the library control"). Recommend, do not decide; the owner decides.

## 9. Repository security policy

A repository security policy records, from evidence in the system rather than assumption:

- **Trusted actors**: who and what may change code, configuration, releases and secrets; which automation acts with which identity.
- **Trust boundaries**: untrusted inputs (users, webhooks, dependencies, model output), the components that enforce controls, and data classifications.
- **Reportability**: what counts as a vulnerability for this project, what is out of scope (for example issues needing an already-compromised host), and how to report privately.
- **Accepted risks**: each with owner, rationale, compensating control and review date.
- **Evidence**: for each statement, the file, configuration or process it was derived from; unverified statements are marked as such.

## 10. Advisory

A public or customer advisory keeps three kinds of evidence apart: what was seen in source inspection, what was reproduced by execution (with environment and version), and what is inferred. Affected and fixed version ranges are verified against released artefacts (tags, packages, images), not only against source history, because backports and build differences can change them. Include severity with its vector and rationale, remediation and workarounds, and a limitations statement naming what was not tested (platforms, configurations, older branches). Coordinate timing through `vulnerability-management`.
