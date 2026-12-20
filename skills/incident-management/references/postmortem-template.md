# Postmortem template and process

## 1. When a postmortem is required

- SEV1 or SEV2 incidents.
- Any confirmed data loss or corruption, or a security or privacy incident (coordinate with the security process).
- Users or customers detected the problem before monitoring did.
- Manual intervention was needed beyond an agreed threshold (for example a rollback or emergency change).
- A near miss that could have been severe.
- Any stakeholder asks for one.

Target: draft within a few business days of resolution, review meeting within two weeks.

## 2. Template

```markdown
# Postmortem: <short descriptive title>

Status: draft | in review | final
Incident ID: <id>      Severity: <final severity>
Authors: <names>       Reviewers: <names>
Date of incident: <YYYY-MM-DD>   Postmortem date: <YYYY-MM-DD>

## Summary
Two to four sentences: what happened, impact, how it was mitigated.

## Impact
- Users/customers affected: <number or percentage, which segments>
- Duration of impact: <start> to <end> (<minutes>)
- SLO impact: <error budget consumed, which SLOs>
- Data impact: <none | delayed | lost | corrupted, with counts>
- Business/contractual impact: <revenue, SLA credits, support tickets>

## Detection
How and when the issue was detected; time from start of impact to detection;
whether alerting worked as intended.

## Response and recovery
Key decisions, mitigations attempted and their effects; time to mitigate.

## Timeline (all times UTC)
| Time | Event |
|---|---|
| 07:21 | Release 2026.12.20-1 begins rollout to eu-west |
| 07:30 | Checkout 5xx rate rises (start of impact) |
| 07:38 | Fast-burn SLO alert pages on-call |
| 07:42 | Incident declared SEV2; roles assigned |
| 08:05 | Rollback started |
| 08:20 | Error rate back within SLO (end of impact) |
| 08:50 | Incident resolved after monitoring window |

## Contributing factors
Describe each condition that made the incident possible, larger or longer.
Consider: change and release process, configuration, capacity, dependencies,
monitoring and alerting, testing gaps, documentation and runbooks, tooling,
organisational and communication factors. Explain why each was reasonable
or invisible at the time. Avoid naming individuals as causes.

## Trigger
The specific event that turned latent conditions into an outage.

## What went well

## Where we got lucky
Conditions that limited impact by chance and should not be relied on.

## What went poorly

## Action items
| ID | Action | Type | Priority | Owner | Due | Tracking link | Status |
|---|---|---|---|---|---|---|---|
| AI-1 | Add config schema validation to the release pipeline that rejects unknown keys | prevent | P1 | <team/person> | <date> | <ticket> | open |
| AI-2 | Alert on checkout 5xx > 2% for 5 min per region | detect | P1 | | | | |
| AI-3 | Make rollback a single command documented in runbook | mitigate | P2 | | | | |

## Lessons learned

## Supporting information
Links to dashboards, logs (access-controlled), incident document, related incidents.
```

## 3. Writing guidance

- Quantify impact with data; state how it was measured and any uncertainty.
- Build the timeline from logs, alerts, chat and deploy records, not memory alone. Use one timezone.
- For each contributing factor ask what in the system or process allowed it, and how the people involved saw the situation at the time.
- Separate the trigger (what happened) from the latent conditions (why it could happen and why impact was not contained).
- Include near-misses and luck honestly; they reveal missing defences.
- Keep personal data, secrets and customer identifiers out; link to access-controlled evidence.

Blameless language examples:

| Avoid | Prefer |
|---|---|
| "Engineer X pushed a bad config." | "A configuration change with an unrecognised key was deployed; the pipeline accepted it because no schema validation existed." |
| "On-call was slow to respond." | "The first page reached on-call 8 minutes after impact began because the alert required 5 minutes of sustained errors and then waited for the next evaluation cycle." |
| "Human error." | Describe the interface, information and time pressure that made the action plausible. |

## 4. Action item quality rules

Each action item must be:
- **Specific and testable**: a reviewer can tell when it is done.
- **Owned**: one accountable owner (a person, with team noted).
- **Prioritised**: by risk reduction, not by ease.
- **Dated**: realistic due date agreed by the owner's team.
- **Typed**: prevent (stop recurrence), detect (find faster), mitigate (reduce impact or time to recover), process (communication, training).
- **Tracked**: in the normal work tracker with an incident label, not only in the document.

Prefer actions that remove whole classes of failure (validation, automation, guardrails, safer defaults) over actions that rely on people being more careful.

## 5. Review meeting facilitation

1. Circulate the draft at least a day before; ask participants to comment on facts.
2. Facilitator (not the author) restates the ground rules: blameless, focus on systems, curiosity.
3. Walk the timeline; correct facts; capture missing events.
4. Discuss contributing factors; test each with "if this had been different, would the incident have been prevented, detected sooner or been smaller?"
5. Agree action items, owners and priorities; remove items with no owner or merge them.
6. Decide distribution: share widely by default, restricting only for security or legal reasons.

## 6. Tracking and trend analysis

- Review open postmortem action items on a fixed cadence (for example weekly in an operations review).
- Report: number open, number overdue, median age, closure rate per quarter.
- Escalate overdue P1 items to leadership; re-plan rather than silently slip.
- Tag incidents by contributing-factor category and by trigger type (deploy, config, capacity, dependency, data, hardware). Review quarterly to find systemic themes and fund cross-cutting fixes.
- Close the loop: when an action item ships, link the change and, where possible, a test or drill that proves it works.
