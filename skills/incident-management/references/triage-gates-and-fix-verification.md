# Triage gates, hypotheses and fix verification

Adds three disciplines to the incident process: checking upstream dependencies before changing your own system, keeping causal hypotheses testable and evidence traceable, and judging whether a fix worked with comparable before and after data.

## 1. Upstream-dependency health gate

Run early in triage, right after confirming impact and before proposing code or configuration changes.

1. List the dependencies on the failing path from the service catalogue: cloud services, identity, payment, DNS, CDN, internal platforms, third-party APIs.
2. For each, check its own health evidence: provider status page and incident feed, your client-side metrics for that dependency (error rate, latency, timeouts by endpoint and region) and the dependency team's on-call channel.
3. Classify each dependency:
   | State | Meaning | Action |
   |---|---|---|
   | Confirmed degraded | provider acknowledges, or your client metrics show clear errors for it | open a provider ticket or page the owner; mitigate on your side (degrade, cache, fail over, circuit-break); do not change your code to "fix" their fault |
   | Suspected | your metrics point to it but the provider shows healthy | collect evidence (request ids, timestamps, regions) and escalate; keep investigating own causes in parallel |
   | Healthy | no signal in either source | continue with own-system diagnosis |
   | Unknown | no telemetry for this dependency | record as a gap; treat as suspected until ruled out |
4. Recheck degraded, suspected and unknown dependencies on a fixed interval (for example every 15 minutes, or at each update cadence) and record each result in the timeline; provider status pages often lag.

**Should:** Do not ship code changes whose only justification is that a metric moved at the same time as the symptom. A change needs a mechanism that explains the symptom and a prediction that can be checked; otherwise mitigate with reversible actions and keep investigating.

## 2. Falsifiable hypotheses and evidence discipline

- **Should:** Write each hypothesis so it can be proven wrong: cause, mechanism, and a prediction - "if the connection pool is exhausted, wait time on the pool metric rises before the first errors, and only hosts on the new release show it". Record the test, the result and the status (open, supported, refuted).
- **Align evidence windows:** compare logs, metrics and traces over the same time range in one time zone (UTC), aligned to the symptom start; note clock skew and metric aggregation intervals, which can shift apparent ordering by a full interval.
- **Provenance:** for each piece of evidence record the query or link, source system, time range and who captured it, so it can be re-run.
- **Redaction:** strip credentials, tokens and personal data from anything pasted into the incident record or shared outside the response team.
- **Approval ledger:** record who approved each risky action (failover, data repair, customer-visible change), when, and on what evidence.
- **Completion states:** close the investigation explicitly as one of: cause confirmed (with evidence), cause probable (evidence and remaining doubt stated), cause unknown (what was ruled out, what telemetry is missing). Do not present a probable cause as confirmed in the postmortem.

## 3. Verifying a fix with comparable windows

Recovery must be shown on user-facing SLIs (see the playbook); this section makes the before and after comparison fair.

- **Agree thresholds first.** Before deploying the fix, write down the SLI, the threshold that counts as fixed, and the minimum number of requests or events needed for a verdict. Deciding after seeing the data invites motivated reading.
- **Split windows at the deployment.** Take the "before" window from the incident period and the "after" window starting when the fix is fully rolled out; exclude the rollout period where old and new versions served traffic together.
- **Match conditions.** Compare like traffic: same endpoints, regions, customer segments and, where traffic is cyclical, the same time of day or day of week. Where possible prefer a concurrent comparison (fixed hosts or a canary versus control) over a before and after comparison in time, because time itself changes traffic and other releases.
- **Three-valued verdict:** fixed (threshold met with the minimum sample), not fixed (threshold clearly missed), or inconclusive (too little traffic, confounding change, overlapping release). Inconclusive means keep monitoring or gather more data, not "resolved".
- Record the queries, windows, sample sizes and verdict in the incident record.
