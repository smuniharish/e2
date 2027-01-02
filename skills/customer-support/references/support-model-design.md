# Support model design

Practical templates for tiers, routing, complaints, quality assurance, knowledge capture and metrics. Adapt names and thresholds to the organisation; the structure is what matters.

## 1. Tier contracts
Write a short contract for each tier so hand-offs are predictable.

| Tier | Resolves | Tools and permissions | Hands off when | Hand-off must include |
|---|---|---|---|---|
| 0 Self-service | Known issues with current articles, standard requests via forms | Portal, guided flows | Customer cannot complete, or flow detects risk | Steps tried, article ids, customer context |
| 1 Front line | Known issues, how-to, account and billing basics, standard requests | Knowledge base, read access, scripted actions within limits | No matching knowledge after search, needs privileged action, time box exceeded | Impact, reproduction, environment, timestamps, what was tried, customer expectation set |
| 2 Specialist | Configuration, integration, data issues, unknown issues within a product area | Diagnostic tools, logs, test tenants | Suspected defect, needs code or infrastructure change, vendor fault | Minimal reproduction, logs with secrets removed, hypothesis, workaround status |
| 3 Engineering / vendor | Defects, platform faults | Source, production tooling under change control | Fix delivered or decision taken | Fix or workaround, release vehicle, known-error record |

Rules that prevent ping-pong:
- The receiving tier may return a case only with a specific missing item, not a generic "need more info".
- Ownership toward the customer stays with one named person unless explicitly transferred and acknowledged.
- Count reassignments; more than two on one case triggers a lead review.

### Swarming variant
- The first competent person to accept a case owns it to resolution.
- Help is pulled through a short-lived swarm channel or a scheduled swarm session; experts advise or pair, they do not take the case away unless ownership is explicitly transferred.
- Works best when cases are novel and experts are few; needs good presence signals and protected time for experts.

## 2. Routing design
1. List routing attributes available at intake: channel, language, product, entitlement, priority, customer-stated category, authenticated identity.
2. Keep the number of queues small; every extra queue loses pooling efficiency.
3. Assign each agent a skill profile with proficiency levels; route to the highest proficiency first, then overflow to lower proficiency after a wait threshold.
4. Separate risky actions (refunds above a limit, account recovery, data export) into a permissioned group with maker-checker controls.
5. Log the routing reason on each assignment so misroutes can be analysed.
6. Review misroute rate monthly (cases reassigned because the first queue lacked skill) and fix intake questions or classifier rules.

Automated classifiers and chat assistants may propose category and priority; require human confirmation for priority 1, complaints, legal and safety categories, and monitor classifier precision by category.

## 3. Complaint handling procedure
A complaint is an expression of dissatisfaction where a response or resolution is expected. Some sectors and jurisdictions define complaints and set response deadlines in law or regulation (jurisdiction-specific; confirm locally).

1. **Receive and record** through any channel; staff must be able to recognise a complaint even when the word is not used. Record date, channel, customer, product, description, desired outcome.
2. **Acknowledge** promptly with a reference, a named owner and the expected timeline.
3. **Assess** severity, potential harm, regulatory relevance and whether immediate action is needed (for example stopping a wrong charge).
4. **Investigate** impartially, gathering the records and talking to the people involved; the investigator should not be the person complained about.
5. **Decide and respond** with the outcome, the reasoning, any remedy, and how to seek an internal review or, where applicable, an external dispute body.
6. **Close** after the response and any remedy are delivered; record customer acceptance or non-acceptance.
7. **Analyse** complaints monthly by cause, product, channel and outcome; feed systemic causes into problem management and product backlog; report to management.
8. **Audit** a sample of complaint records each quarter for timeliness, fairness of decisions and completeness.

Design checks for the process: a customer can find the complaint route without searching hard; complaining costs them nothing; they hear back within the stated time; the decision maker is independent of the matter; their data is protected; one person is accountable for each complaint and someone senior is accountable for the process; staff are trained to handle complaints; and results feed improvement.

## 4. Quality assurance rubric
Score sampled cases on a small set of observable criteria. Example with weights:

| Criterion | What good looks like | Weight |
|---|---|---|
| Correctness | Diagnosis and answer are technically right; no unsafe advice | 30 |
| Policy and compliance | Identity verified as required; no secrets requested; data minimised; correct entitlement | 25 (any critical breach fails the case) |
| Resolution ownership | Clear next step, owner and update time; case not bounced | 15 |
| Customer effort | Customer did not have to repeat information or chase | 15 |
| Communication | Clear, empathetic, plain language, accessible | 10 |
| Documentation | Case notes let another agent continue; knowledge linked or created | 5 |

Calibrate monthly: several reviewers score the same cases; discuss gaps until scores converge. Use QA for coaching, not as a sole performance-rating input.

## 5. Knowledge capture in the flow of work
- **Search first** using the customer's words; the search itself reveals whether knowledge exists.
- **Capture while solving**: record the issue in the customer's terms, the environment, the resolution and the cause when known. Use a simple template (issue, environment, resolution, cause).
- **Reuse is review**: every time an article is used, the user confirms it is correct, improves it if allowed, or flags it.
- **Article states**: draft (work in progress), not validated (usable internally), validated (fit for wider audience), published externally, archived. Grant editing rights by demonstrated competence.
- **Evolve**: monthly, analyse which articles are reused most, which issues have no article, and which articles should be fixed at the source by product or documentation changes.
- Measure self-service success by absence of a follow-up assisted contact within a window, not by article views.

## 6. Metric definitions
Write definitions down and compute from event timestamps.

| Metric | Definition | Notes |
|---|---|---|
| First response time | Time from case creation to first human (or meaningful automated) response | State whether business hours apply |
| Time to resolution | Creation to resolved, minus pause time if pauses are allowed | Report median and 90th percentile, not only mean |
| First-contact resolution | Share of cases resolved in the first interaction without a follow-up contact on the same issue within N days | Define N (for example 7) and how "same issue" is detected |
| Reopen rate | Share of resolved cases reopened within the reopen window | Window rules in `ticket-lifecycle` |
| Repeat-contact rate | Share of customers contacting again on the same issue within N days | Catches reopen evasion via new tickets |
| Backlog age | Distribution of age of open cases | Track the oldest decile explicitly |
| Abandonment rate | Share of queued contacts that leave before answer | Exclude very short abandons only if defined |
| Customer satisfaction / effort | Post-contact survey | Low response and selection bias; never use alone |
| Contacts per customer or per order | Demand normalised by business volume | Best indicator that prevention works |

Survey caution: post-contact surveys suffer non-response and selection bias; compare responders with non-responders on operational measures before trusting trends.

## 7. Weekly operations review agenda
1. Volume vs forecast by channel; top five contact drivers and their trend.
2. Service level, abandonment, response and resolution percentiles by priority.
3. Backlog size and age; oldest cases with owners and next actions.
4. Reopen, repeat-contact and FCR; three sampled failures discussed.
5. Complaints: new, overdue, themes.
6. Knowledge: articles created, flagged, fixed; self-service success.
7. Corrective actions: owner, due date, status; new actions agreed.

## 8. Omnichannel identity and channel switching

**Identity resolution.** Link contacts to one customer record with a primary key (account id or verified email) and secondary keys (phone, order number, device id, verified social account). Treat unverified social handles and display names as unverified: link tentatively, and never disclose account details or make changes until the person is verified through an approved method. Record which key matched and how confidently.

**One case per issue.** When the same issue arrives through several channels, merge the contacts into one case with a single history (transcripts, attachments, actions) visible to every agent, so the customer never has to explain again.

**Channel-switch protocol.** Move a conversation when:
- personal or account data would otherwise be shared on a public channel (move public social to private messaging or a secure channel);
- the issue needs more back-and-forth or diagnosis than the channel supports;
- documents, identity verification or payments must be exchanged securely.

Explain why ("so we can look at your account securely"), give the exact next step, carry the case reference and context over, and close the loop in the original public thread where appropriate without personal data.

**Channel rollout.** Launch a new channel only when it has trained staff for its hours, a per-channel response and resolution target, routing into the same case system, knowledge content suitable for it, and reporting in place. Pilot with a subset of customers or hours first.

**Monitor** per channel and across channels: channel-switch rate (cases that moved channel, and why), repeat-contact rate for the same issue within a set period, first-contact resolution and satisfaction. A rising switch or repeat-contact rate shows a channel failing at its job. Map channel changes into the journey maps owned by `customer-experience`.

## 9. Field visits as a support channel

When a case needs a technician on site, the visit becomes part of the case rather than a separate process. Field scheduling, dispatch, van stock and first-time-fix practice are in `facilities-asset-management` ([field-service-operations.md](../../facilities-asset-management/references/field-service-operations.md)). From the support side:

- **Before booking:** exhaust remote diagnosis with a checklist, confirm entitlement (warranty, contract or chargeable), capture symptom, asset id, site access details and safety information, and predict likely parts.
- **Booking:** offer only windows the schedule can keep; confirm by the customer's chosen channel; keep the case reference on every message.
- **Ownership:** the case stays open, with one owner, until the customer confirms resolution; a visit that ends without a fix creates a linked follow-up, not a new case.
- **No-access:** follow the documented no-access procedure, tell the customer what happened and offer rebooking; apply charges only as the contract allows.
- **Metrics:** report first-time fix, repeat visits for the same issue within a set period, on-time arrival and satisfaction after visits alongside remote resolution metrics.
