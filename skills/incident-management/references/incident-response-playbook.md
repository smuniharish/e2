# Incident response playbook

## 1. Declaration criteria

Declare an incident (and open a dedicated channel) when any of the following holds:
- User-visible impact on a critical flow, or SLO burn rate high enough to page.
- More than one team or more than two responders are needed.
- Data integrity, data loss, privacy or security is in doubt.
- External or executive communication will be needed.
- The on-call engineer has not mitigated within the agreed time box (for example 15-30 minutes).
- The responder is unsure. Downgrading or closing a declared incident is cheap.

Who may declare: any engineer on call or anyone who observes qualifying impact. Who may close: the IC, after the recovery monitoring window.

## 2. Severity matrix (template)

Fill in thresholds from your SLOs and business impact model.

| Dimension | SEV1 | SEV2 | SEV3 | SEV4 |
|---|---|---|---|---|
| Users affected | Most or all users of a critical flow | Significant subset, or a non-critical flow fully down | Small subset, workaround exists | None currently |
| Data | Loss or corruption confirmed or likely | Delayed or stale data | None | None |
| Security | Compromise suspected | Vulnerability actively probed | Hardening gap | - |
| SLO | Error budget for the period consumed within hours | Fast burn alert firing | Slow burn | Within budget |
| Revenue / contractual | Material loss or SLA breach likely | Possible | Unlikely | None |
| Staffing | IC, OL, CL, scribe; leadership informed | IC, OL; CL if customers notice | Owning team | Ticket |
| Internal cadence | 15-30 min | 30-60 min | Milestones | As needed |

Severity is set by the worst applicable dimension and revisited at each update.

## 3. Role cards

**Incident commander**
- Announces "I am IC" and the severity; assigns OL, CL and scribe.
- Maintains the big picture: impact, workstreams, decisions, risks.
- Approves risky actions; ensures one change at a time where feasible.
- Sets and keeps the update cadence with the CL.
- Decides escalation and when to hand off; declares resolution.
- Does not do hands-on debugging while commanding (except in very small incidents).

**Operations lead**
- Owns technical mitigation and investigation; assigns workstreams with owners and check-in times.
- Announces production actions before executing; reports results.
- Requests specialists through the IC.

**Communications lead**
- Drafts and posts internal updates and status page entries; keeps customer support briefed.
- Fields inbound questions so responders are not interrupted.
- Ensures external wording is factual, avoids speculation and blame, and is approved where policy requires.

**Scribe**
- Records timestamped observations, hypotheses, decisions, actions and results in the incident document.
- Captures links to graphs, logs and changes (not raw sensitive data).

**Subject-matter experts**
- Work within an assigned workstream; report to the OL.

## 4. First 15 minutes checklist

- [ ] Channel opened with the standard naming convention; declaration message posted.
- [ ] Roles named; IC acknowledged.
- [ ] Impact statement: what is broken, for whom, since when, how measured.
- [ ] Recent changes reviewed: deploys, config pushes, flag flips, infrastructure maintenance, dependency incidents.
- [ ] Candidate mitigation chosen (rollback, flag off, failover, shed load) and its risks stated.
- [ ] Change freeze declared for affected systems if needed.
- [ ] First stakeholder update posted with next update time.

## 5. Escalation ladder

| Trigger | Escalate to |
|---|---|
| Owning team cannot mitigate within the time box | Secondary on-call, then team lead |
| Dependency suspected | Dependency team's on-call via their escalation path |
| Security compromise or personal data exposure possible | Security incident response; privacy officer; legal |
| SEV1 or contractual SLA breach likely | Engineering leadership and customer-facing leadership |
| Need for public statement beyond status page | Communications / PR owner |
| Responder fatigue or incident exceeding a shift | Next rotation; schedule IC and OL handoffs |

## 6. Communication rules

- Every update contains: severity, current impact, actions since last update, next steps, next update time.
- Internal and external messages must be consistent; external messages omit internal speculation and names.
- Status page lifecycle: investigating -> identified -> monitoring -> resolved; post the first entry quickly even if cause is unknown.
- Keep a single source of truth (the incident document); chat is for coordination.
- Do not post secrets, tokens, customer identifiers or raw logs with personal data.

## 7. Handoff procedure

1. Outgoing IC prepares the handoff summary: state, severity, impact trend, mitigations and outcomes, open hypotheses with owners, pending risky actions, comms state and next update time, escalations in flight.
2. Incoming IC reads it, asks questions, and confirms "I have command" with a timestamp in the channel.
3. Scribe records the handoff in the timeline.
4. Outgoing IC remains available for a short overlap, then rests.

Plan handoffs before fatigue: long incidents should rotate responders roughly every few hours and never exceed a safe working period.

## 8. Recovery and closure

- Confirm recovery with user-facing SLIs (success rate, latency) for a defined monitoring window, typically 30-60 minutes for fast-moving signals, longer for batch or daily processes.
- Remove temporary mitigations deliberately (for example re-enable a flag) as tracked changes, not silently.
- Record end of impact, resolution time, final severity and a short impact summary.
- Create the postmortem document and assign an author and a review date.

## 9. On-call health measures

| Measure | Healthy direction |
|---|---|
| Pages per on-call shift | Low enough that each incident gets proper follow-up (many teams target no more than a couple of incidents per shift) |
| Out-of-hours pages | Trending down; each reviewed |
| Alert precision (pages that needed action / all pages) | High; non-actionable alerts removed or downgraded |
| Repeat incidents from the same cause | Zero; indicates action items closing |
| Time spent on operational work vs engineering work | Capped (for example at about half) with escalation when exceeded |
| Rotation size and coverage | Enough people that shifts are spaced for rest; follow-the-sun where possible |
| Onboarding | Shadow and reverse-shadow shifts before primary; drills on the IC role |

Review these monthly; treat sustained overload as a reliability risk, rebalance work, and fund fixes for top page sources.

## 10. Drills and game days

- Run tabletop exercises for SEV1 scenarios (region loss, data corruption, credential leak) with someone new as IC.
- Inject faults in a controlled environment and practise declaration, roles, comms and rollback.
- After each drill, record gaps in runbooks, tooling and access, and track fixes like incident action items.
