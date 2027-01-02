# Finding validation and evidence

Load this reference when validating candidate security findings (from scanners, code review, threat models, bug reports or an earlier assessment) before they are reported, fixed or closed. It defines the per-candidate validation record, the evidence to keep, and how to report what was and was not executed. The shared finding, triage and fix-verification records are in `security-engineering` ([security-findings-workflow.md](../../security-engineering/references/security-findings-workflow.md)); this file covers the validation pass itself. Tool output triage rules are in [test-planning.md](test-planning.md) section 5.

## 1. Preconditions

- **Authorisation:** written scope naming targets, environments, allowed techniques, time windows and contacts. Dynamic validation runs only against authorised, isolated or explicitly approved targets; never against production unless the authorisation says so.
- **Mode:** state whether validation is static only (reading code, configuration and tool output), offline execution (local build, container, test harness) or live dynamic testing. Moving to a mode with more authority needs approval.
- **Target binding:** repository and commit, build or image digest, configuration and environment used. Results apply to that target only.
- **Safety:** no destructive payloads, no access to real personal data beyond what the scope allows, and stop and escalate immediately on signs of a real compromise.

## 2. Validation record per candidate

| Field | Content |
| --- | --- |
| Candidate id and source | Where the candidate came from (tool, rule id, reviewer, report) |
| Claim | The weakness and impact claimed, in one sentence |
| Validation method | Static reasoning, offline execution, or live test, and why this method was chosen |
| Commands and steps actually run | Exact commands, requests or test cases with timestamps; not the ones planned but not run |
| Evidence retained | Paths or ids of stored artefacts: logs, request and response pairs, test files, screenshots, traces, with hashes where integrity matters |
| Counterevidence | Controls or conditions found that could block the claim, and whether each was ruled out |
| Proof gaps | What remains unshown, for example "reachability from unauthenticated route not demonstrated" |
| Disposition | Exactly one of: Confirmed, Disproved, Unresolved, Not validated. Static-only evidence is recorded in Method and Confidence, not as a separate disposition |
| Confidence | High, medium or low, with a one-line rationale tied to the evidence |
| Limitations | Environment differences from production, missing deployment information, tools that failed |

## 3. Choosing the disposition and confidence

| Situation | Disposition | Confidence guide |
| --- | --- | --- |
| Executed test reproduces impact on the bound target, no counterevidence open | Confirmed | High |
| Static path complete from entry point to sink, not executed, no open counterevidence | Confirmed | Medium; Method "static", label as not executed |
| Blocking control verified by evidence, or path unreachable | Disproved | High when verified by test, medium when by reading only |
| Path plausible but key step unverified | Unresolved | State the smallest fact that would settle it and who can provide it |
| Deployment configuration unknown (proxy, WAF, feature flag, auth setting) | Unresolved or confirmed with a stated assumption | Missing deployment evidence is a limitation, not evidence of safety |

Rules:

- Label static conclusions and executed results separately in every report; never merge them into one "validated" label.
- Do not downgrade a finding because a compensating control might exist somewhere; show it.
- Do not disprove a finding only because a quick reproduction attempt failed; record the attempt and keep it unresolved unless the blocking reason is found.
- Group candidates sharing a root cause into one finding with several instances.

## 4. Closure table

Report the validation pass as a table so reviewers can see every candidate's fate:

| Candidate | Disposition | Method | Confidence | Evidence ref | Proof gap or limitation | Next action and owner |
| --- | --- | --- | --- | --- | --- | --- |
| C-01 SQL injection in search | Confirmed | Offline execution | High | ev/C-01/ | None | Fix; service owner |
| C-02 Open redirect | Disproved | Static + test | High | ev/C-02/ | None | Close |
| C-03 Missing authorisation on export | Unresolved | Static | Low | ev/C-03/ | Gateway policy in production unknown | Platform team to confirm policy |

Every candidate from the input appears exactly once. Candidates not examined are listed with disposition Not validated and the reason (out of scope, time limit, tool failure).

## 5. Offline and limited environments

When validation runs without network access or outside the real deployment:

- Record which services were stubbed or absent and how that could change the result.
- Keep versions of dependencies and base images identical to the target where possible; record any difference.
- Do not fetch exploit code or payloads from untrusted sources into the environment; write minimal test cases instead.

## 6. Failure modes

- Reporting planned commands as if they were run.
- Evidence kept only in a chat or terminal scroll-back, lost before review.
- "Validated" used for both read-only reasoning and executed proof.
- Treating absence of deployment information as proof that a control exists.
- Silently dropping candidates that could not be validated.
- Testing outside the authorised scope to "just check quickly".
