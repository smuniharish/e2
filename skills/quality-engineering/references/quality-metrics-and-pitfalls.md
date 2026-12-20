# Quality Metrics and Their Pitfalls

A metric is useful when it informs a decision. Every metric below lists what it can tell you, how it fails, and what to pair it with. Default rule: use metrics to learn about the system, never as targets for individuals; once a measure becomes a target it tends to stop measuring what it used to.

## 1. Metric catalogue

| Metric | Definition | Useful for | Pitfalls | Pair with |
|---|---|---|---|---|
| Escaped defects | Defects found by customers or in production per release, by severity, within a fixed window | Outcome signal of the whole quality system | Under-reporting; depends on usage; window must be fixed | Severity, trigger, usage volume |
| Defect removal efficiency | Defects found before release / all defects found (including a fixed post-release window) | Effectiveness of pre-release activities | Looks good if customers have not yet found defects; small numbers | Escapes by type and origin |
| Phase containment | Share of defects introduced in a phase that are found in the same phase | Which activities leak | Needs reliable origin-phase data | Origin x detection matrix |
| Defect density | Defects per size unit (per KLOC, per function point, per change) | Comparing components within one codebase | Size measures are gameable; different reporting practices make cross-team comparison invalid | Churn, complexity, usage |
| Defect arrival and closure trend | New and closed defects per week during stabilisation | Convergence toward release | Changing test effort changes arrival | Test effort, open critical count |
| Mean time to restore / failed-deployment recovery time | Time from failure to service restored | Resilience and response capability | Averages hide long tails; definition of "restored" varies | Percentiles; incident count |
| Change fail rate | Share of deployments that cause a failure needing remediation | Release stability | Depends on what counts as failure; incentive to hide or batch changes | Deployment frequency, rework rate |
| Deployment rework rate | Share of deployments that were unplanned (fixing a previous change) | Instability hidden in "successful" deploys | Needs reliable labelling of planned vs unplanned | Change fail rate |
| Code coverage | Share of statements, branches or conditions executed by tests | Finding untested code | High coverage with weak assertions; target-chasing produces useless tests | Mutation score, escape data |
| Mutation score | Share of injected faults killed by the test suite | Strength of assertions | Expensive; equivalent mutants; not meaningful as a universal target | Coverage, risk ranking |
| Flaky test rate | Tests that pass and fail on the same code | Trust in the suite | Hidden by automatic retries | Quarantine age |
| Test suite duration | Time from commit to test result | Feedback speed | Shortened by deleting useful tests | Escapes, coverage of critical paths |
| Static analysis findings | Count by rule and severity | Trends and hotspots | Counts depend on rule set; suppression games; noise | New findings per change |
| Customer-reported issues / support contacts | Contacts per active user or per release | Quality in use | Mixed with how-to questions; seasonality | Classification of contacts |
| User satisfaction or task success | Survey or usability measures | Interaction quality | Survey bias; small samples | Behavioural data |

### Delivery throughput and instability together
Delivery performance research now describes five metrics: change lead time, deployment frequency and failed-deployment recovery time (throughput), and change fail rate and deployment rework rate (instability). Read them together: high throughput with rising instability is not improvement. Known misuses: setting them as goals, picking one metric as the measure of success, using industry comparisons as a reason not to improve, and comparing teams whose systems and contexts differ.

Freshness: five-metric delivery model as currently published; last reviewed 2026-12.

## 2. Systemic pitfalls

- **Goal displacement.** Rewarding low defect counts suppresses reporting; rewarding high counts inflates trivial reports. Keep defect data separate from performance evaluation.
- **Averages over skewed data.** Recovery times, cycle times and defect ages are heavily skewed; report medians and high percentiles.
- **Ratios with small denominators.** One escape out of three changes is 33% change fail rate; show counts and use trends over longer windows.
- **Unlike comparisons.** Teams differ in domain, architecture, legacy load and reporting habits; compare a team with its own past.
- **Survivorship and window effects.** Defects in recently released versions are under-counted until enough time passes.
- **Proxy drift.** Coverage was meant to reveal untested code; when it becomes a gate, tests are written to execute lines, not to check behaviour.
- **Too many metrics.** A dashboard with 40 numbers drives no decision. Choose a few, each tied to a question.

## 3. Choosing a balanced set

Use a goal-question-metric chain:
1. **Goal:** reduce customer-impacting defects in checkout without slowing delivery.
2. **Questions:** Where do escapes come from? Are we catching them earlier over time? Is delivery speed stable?
3. **Metrics:** escapes by origin and trigger per release (90-day window); phase containment for requirements and code; change lead time and change fail rate; flaky test rate.

Include at least one outcome metric (escapes, incidents, user task success), one process metric (containment, test speed) and one counter-metric that would reveal gaming or harm (throughput if you are targeting stability, and vice versa).

## 4. Test strategy across levels

| Level | Objective | Typical techniques | Entry criteria | Exit criteria |
|---|---|---|---|---|
| Static (reviews, analysis) | Find defects without execution, early | Requirement and design review, code review, static analysis, model checking | Artefact ready for review | Findings resolved or accepted |
| Unit / component | Verify a unit's logic in isolation | Equivalence partitions, boundaries, property-based tests, mutation testing | Code compiles; unit design known | Agreed coverage of risks; all pass |
| Integration / contract | Verify interfaces and interactions | Contract tests, API tests, integration with real dependencies in containers | Components pass unit tests | Interfaces exercised incl. error paths |
| System | Verify end-to-end behaviour and non-functional characteristics | Scenario tests, performance, security, recovery, configuration tests | Stable build in representative environment | Requirements covered; non-functional targets met |
| Acceptance | Validate fitness for users and business | User acceptance, operational acceptance, usability tests, beta | System test exit met | Stakeholder acceptance recorded |
| Production | Detect what slipped through | Synthetic monitoring, canaries, error tracking, SLOs | Release passed gates | Ongoing |

Choose techniques by risk: high-risk logic gets property-based and mutation testing; high-risk interfaces get contract tests; high-risk user journeys get end-to-end and usability tests; high-risk non-functional characteristics get dedicated tests. See `testing-engineering` for implementation.

## 5. Quality gates

Design rules:
- Each gate answers a yes/no question with objective evidence (tests passed on this digest, no unresolved critical findings, approvals present).
- Each gate has an owner who can waive it; waivers are recorded with reason, risk acceptance and expiry.
- Gates run as early as possible: pre-merge checks for code-level issues, pre-release checks for system-level evidence.
- Track waiver frequency; a gate waived more than occasionally is either wrong or ignored.
- Avoid gates on proxies with strong gaming incentives (absolute coverage thresholds on legacy code); prefer "no decrease on changed code" or "new code coverage" with review.

Example release gate:
```text
- All required suites pass on the release candidate digest.
- No open defects of severity 1-2 against the release scope (or each has an approved risk acceptance).
- Non-functional checks for changed areas passed (performance budget, security scan, accessibility check).
- Escapes from the previous release analysed and actions tracked.
- Rollback rehearsed for changes flagged high risk.
```
