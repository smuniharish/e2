# Technical evaluation toolkit

## 1. Discovery question bank

Ask in layers. Move to the next layer only when the current one is clear enough to design against.

### Outcomes and metrics
- What business result must this initiative deliver, by when, and how will it be measured?
- What is the baseline value of that measure today, and where does the number come from?
- Who is accountable for the result, and who funds it?

### Current workflow and pain
- Walk me through the process step by step, from trigger to completion. Where do delays, errors or rework occur?
- What workarounds exist (spreadsheets, manual re-keying, scripts)? Who maintains them?
- What happened the last time this process failed? What did it cost?

### Environment and integrations
- Which systems hold the source data and which consume the result? How do they connect today (API, file transfer, database link, manual)?
- What are typical and peak volumes (records, users, transactions per hour), and how fast are they growing?
- Where must data reside and who may access it? Which identity provider is used?
- What deployment models are acceptable (vendor-hosted, customer cloud, on premises)?

### Constraints and non-functional needs
- What availability, recovery and response-time expectations apply? Are they contractual or aspirational?
- Which security, privacy, accessibility or sector requirements must be evidenced, and in what form (certification, report, questionnaire, test)?
- What change windows, freeze periods or approval boards affect implementation?

### Decision criteria and process
- How will you evaluate options, and which criteria are must-have?
- Who evaluates technically, who approves architecture and security, and who signs?
- What would make you confident enough to decide without a proof of concept?

## 2. Requirement and fit-gap matrix

| ID | Requirement (testable) | Type | Priority | Source and owner | Fit class | Evidence | Effort | Assumptions | Risk |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Finance users can approve invoices up to their delegated limit from mobile and desktop | Functional | Must | AP manager, workshop 1 | Configuration | Admin guide section on approval rules, tested in sandbox | 2 days | Limits supplied as a file | Low |
| R-02 | Import 50,000 invoice lines nightly within a 2-hour window | Performance efficiency | Must | IT lead, email of 3 March | Integration | Load test on comparable volume; to be confirmed in PoC | 5 days | Source system exports via file | Medium |
| R-03 | Single sign-on with the customer's identity provider using SAML 2.0 or OIDC | Security | Must | Security architect | Out of the box | Product integration documentation | 1 day | Customer configures IdP | Low |
| R-04 | Screen reader users can complete approval tasks | Interaction capability (accessibility) | Must | Accessibility lead | Gap for one screen | Accessibility conformance report | Partner fix or roadmap (approval needed) | None | High |
| R-05 | Data stored only in the customer's region | Security / compliance | Must | Data protection officer | Out of the box | Hosting region documentation | 0 | Region available for subscription tier | Low |

Fit classes: out of the box; configuration; integration or extension; partner; workaround; roadmap (approved only); gap. Evidence must be a document reference, test result or approved statement with a date, never memory.

Rollup: count musts by fit class. Any must-have gap without a mitigation is a go/no-go decision for the sales leader and sponsor, not something to resolve in the proposal wording.

## 3. Risk entries for gaps and assumptions

| Risk | Likelihood (1-5) | Impact (1-5) | Score | Treatment | Owner | Review date |
|---|---|---|---|---|---|---|
| Nightly import exceeds window at peak month-end volume | 3 | 4 | 12 | Mitigate: test at 1.5x peak in PoC; design incremental loads | SE lead | PoC midpoint |
| Accessibility gap on approval screen blocks rollout | 2 | 5 | 10 | Mitigate or avoid: confirm fix plan with product before proposal | Product manager | Before proposal |

Use the organisation's own risk matrix and thresholds; escalate anything scored in its high band before committing.

## 4. Proof-of-concept charter template

| Section | Content |
|---|---|
| Objective | The decision this PoC enables and the uncertainty it resolves |
| In scope | Requirements under test (IDs) |
| Out of scope | Everything else, explicitly |
| Environment | Who provides it, configuration baseline, access method, teardown date |
| Data | Synthetic or masked data; if real data is unavoidable, the agreement and controls that apply |
| Participants and time | Named people on both sides and hours per week |
| Timeline | Kick-off, midpoint review, readout dates |
| Success criteria | One row per must-have tested: measure, threshold, method, evidence, owner |
| Exit criteria | Conditions that stop the PoC early |
| Costs and ownership | Who pays for what; who owns configurations created |
| Next step on success | The commercial decision and date agreed in advance |
| Sign-off | Customer sponsor and vendor sponsor |

### Worked scorecard (illustrative)

| ID | Criterion | Threshold | Method | Result | Pass |
|---|---|---|---|---|---|
| R-02 | Nightly import of 50,000 lines | Completes in at most 120 minutes on 3 consecutive runs | Timed job logs exported by the customer | 74, 81, 79 minutes | Yes |
| R-02b | Peak month-end load at 75,000 lines | At most 120 minutes | Same | 118 minutes | Yes, with low margin; record as risk |
| R-03 | SSO login for 10 pilot users | 10 of 10 succeed; no local passwords | Customer IdP logs | 10 of 10 | Yes |
| R-01 | Approval routing for 20 sample invoices across 4 limit bands | 20 of 20 routed correctly | Test script with expected approver | 19 of 20; one misconfigured limit fixed and retested | Yes after fix |

Readout: present results against criteria, the evidence, residual risks (R-02b margin), and the pre-agreed next step. Do not reinterpret thresholds after the fact.

Exit criteria examples: a must-have fails with no fix within the timebox; customer participants unavailable for more than one week; scope expanded without re-signing the charter.

## 5. Demo design checklist

- [ ] Opens with the customer's stated outcome and baseline metric.
- [ ] Follows their workflow, in their terminology.
- [ ] Shows only capabilities relevant to their must-haves; parks the rest.
- [ ] Uses synthetic or approved data.
- [ ] Each segment ends with the change in the metric and a check-in question.
- [ ] Roadmap items, if shown, are labelled forward-looking and approved.
- [ ] Rehearsed end to end; fallback recording or screenshots ready.

## 6. Proposal assumptions and exclusions

Typical assumptions to make explicit:
- Customer provides environments, access and named staff on agreed dates.
- Source data quality meets an agreed threshold; cleansing beyond it is a change request.
- Integrations use documented, supported interfaces on the stated versions.
- Volumes and growth match discovery figures; material increases trigger re-sizing.

Typical exclusions: custom development not listed, third-party licences, data migration beyond stated objects, training beyond stated sessions, changes to customer systems.

## 7. Delivery handoff checklist

- [ ] Requirements and fit-gap matrix, final version.
- [ ] PoC or pilot results with evidence.
- [ ] Every commitment made (features, timelines, service levels) with approver.
- [ ] Customer decisions and the people who made them.
- [ ] Open risks and assumptions with owners.
- [ ] Environments, credentials transfer plan (never shared in documents), and data to be deleted.
- [ ] Walkthrough meeting held; delivery lead confirms acceptance.

Freshness: product capabilities, supported identity protocols and hosting regions change; confirm against current product documentation; last reviewed 2026-12.
