---
name: quality-engineering
description: Plan, build in and measure product and process quality across the lifecycle. Covers selecting and quantifying quality characteristics with a product quality model, risk-based test strategy across levels, quality gates, defect taxonomy and orthogonal classification, escape and phase-containment analysis, cost of quality, quality metrics with their pitfalls, and feeding defects back into process improvement. Use when defining what good enough means for a product, designing a test or quality strategy, analysing why defects reach customers, choosing quality metrics, or setting release quality criteria.
---

# Quality Engineering

## Purpose
Make quality an engineered property: agree which quality characteristics matter and how they are measured, prevent defects where they are cheapest to prevent, detect the rest as close as possible to where they were introduced, and use defect data to improve the process rather than to judge people.

## When to use
- Defining quality requirements and acceptance criteria beyond functional behaviour.
- Designing a test strategy or quality plan for a product, release or programme.
- Customers are finding defects that should have been caught; escape analysis is needed.
- Choosing quality metrics, dashboards or release gates, or reviewing ones that are misbehaving.
- Setting up a quality management or continuous improvement loop for engineering.

## Scope and non-goals
Quality engineering is the strategy and measurement layer; route the execution depth:

| Task signal | Specialist skill |
|---|---|
| Writing and structuring automated tests, test doubles, flaky tests | `testing-engineering` |
| Process capability, control charts, improvement cycles | `quality-process-improvement` |
| Root cause of a specific defect or incident | `root-cause-analysis` |
| Requirements quality and acceptance criteria | `requirements-engineering` |
| Code review practice | `code-review` |
| Data correctness and pipeline quality | `data-quality-engineering` |
| Delivery flow and stability metrics | `devops-delivery` |
| Performance, security, accessibility, safety characteristics | `performance-engineering`, `security-engineering`, `accessibility-engineering`, `safety-critical-engineering` |

## Required inputs and context
Before applying this skill, inspect the existing repository, system boundary, applicable instructions, relevant source files, tests, deployment/runtime context and available tools. Establish what is known, assumed and unknown. Do not invent unavailable measurements, standards editions, environment details or capabilities. If a missing fact changes safety, legality, security, architecture or irreversible action, seek the appropriate human/domain decision rather than guessing.

Specifically: product context and users, consequences of failure, regulatory or contractual quality obligations, existing quality management system, test assets and coverage, defect tracker data (with fields and their reliability), incident history, release cadence and current gates.

## Key concepts
- **Product quality model.** A structured set of characteristics: functional suitability, performance efficiency, compatibility, interaction capability (usability), reliability, security, maintainability, flexibility (portability) and safety, each with sub-characteristics. These names follow ISO/IEC 25010:2023, which renamed usability and portability and added safety; older documents may use the 2011 names. Use it as a checklist to select the few that matter and make them measurable; not every characteristic needs a target.
- **Quality in use.** Effectiveness, efficiency, satisfaction and freedom from risk experienced by real users in context; the ultimate test of product quality.
- **Verification vs validation.** Did we build it right (conforms to specification) vs did we build the right thing (meets user needs in context).
- **Prevention, appraisal, failure costs.** Cost of quality splits into prevention (training, design reviews, standards), appraisal (testing, inspection) and failure (internal rework, external defects, incidents). Failure costs rise sharply the later a defect is found.
- **Defect taxonomy.** Classifying defects by type (what was fixed), trigger (what exposed it), origin phase (where it was introduced), detection phase (where it was found), severity and impact. Orthogonal classification uses a small set of mutually exclusive attributes so distributions reveal process signals.
- **Escape.** A defect found in a later phase than the one in which it could reasonably have been detected; especially, found by customers.
- **Phase containment effectiveness.** Of defects introduced in a phase, the share found in that same phase.
- **Quality management loop.** Plan, do, check, act with documented processes, objectives, measurement, corrective action and management review.

## Workflow
1. Understand the context: users, failure consequences, obligations, and current quality pain (incidents, escapes, support load, slow releases).
2. Select the relevant quality characteristics using the quality model; for each, write a measurable requirement with metric, target, measurement method and conditions.
3. Do a product risk analysis: for each feature or component, likelihood of defects (complexity, change rate, novelty, past defect density) times impact (users affected, safety, money, data, reputation). Rank.
4. Write the test and quality strategy driven by risk: which levels (unit, integration, contract, system, acceptance), which types (functional, performance, security, usability, accessibility, recovery), which static techniques (review, analysis, formal methods), how much automation, and entry and exit criteria per level.
5. Put prevention first: requirements and design reviews, coding standards enforced by tools, static analysis, threat and hazard analysis where relevant, pairing or review on high-risk areas.
6. Define quality gates at the points where they are cheapest to enforce (pre-merge, pre-release), each with objective criteria and an owner who can waive with a recorded reason.
7. Define the defect taxonomy and capture rules: type, trigger, origin phase, detection phase, severity, component; keep the set small and train people on it; check inter-rater consistency on a sample.
8. Collect and analyse defect data each release: distributions by type and trigger, phase containment, escape list with root causes, defect arrival trend.
9. Run escape analysis on every customer-found or high-severity defect: where was it introduced, which activity should have caught it, why did it not, which systemic change prevents the class.
10. Choose a small, balanced metric set (outcome, process and leading indicators) with known pitfalls; review regularly and retire metrics that drive the wrong behaviour.
11. Feed findings into improvement actions with owners and due dates; verify effectiveness by re-measuring.
12. Report quality status against objectives with evidence and uncertainty, not as a single score.

## Decision guidance

### How much testing at which level?
| Signal | Emphasis |
|---|---|
| Complex logic, many edge cases | Unit and property-based tests; mutation testing to check test strength |
| Many services and teams | Contract tests between services; fewer broad end-to-end tests |
| Integration with external systems | Integration tests against realistic fakes plus a small set of live checks |
| User workflows with high business impact | A few end-to-end tests of critical journeys; synthetic monitoring in production |
| Non-functional risk (load, security, usability, accessibility) | Dedicated tests and reviews by the specialist skill, scheduled by risk |
| Safety-related or regulated | Requirements-based tests with traceability, structural coverage targets, independence |

### Gates: block or inform?
Block on objective, reliable checks tied to user or safety impact (failing tests, critical vulnerabilities, missing approvals). Inform (dashboard, review) on noisy or proxy measures (coverage percentage, static analysis counts). A gate that is waived routinely is a broken gate: fix the check or remove it.

### Prevent or detect?
Prevent when a defect class is frequent and its cause is systematic (ambiguous requirements, unsafe API, missing validation library). Detect when defects are rare and diverse. Escape analysis tells you which situation you are in.

## Core practices
- **Must:** Specify the product quality characteristics that matter for the context - selected from a structured quality model - as measurable requirements with targets and measurement methods, and verify each before release.
- **Must:** Run quality management as a documented plan-do-check-act loop: defined processes and objectives, measured results, corrective action on nonconformities with verified effectiveness, and periodic review.
- **Should:** Classify defects with a small set of orthogonal attributes (defect type, trigger, origin and detection phase) and read the distributions as signals about which development activities need to change.
- **Should:** Derive the test strategy from product risk, with distinct objectives, techniques and entry and exit criteria for each test level, and combine static and dynamic techniques.
- **Should:** Track delivery throughput and instability together, use them to improve the system rather than as targets for individuals or teams, and never compare unlike contexts.

## Implementation patterns

Quality requirement template:
```text
Characteristic: reliability / availability
Requirement: checkout API succeeds for 99.9% of valid requests per rolling 28 days
Measure: server-side success ratio from gateway logs, excluding client errors (4xx except 429)
Conditions: production traffic; dependent payment provider outages counted
Verification: SLO dashboard; pre-release fault injection of provider timeouts
Owner: payments team
```

Defect record minimum fields: id, title, component, severity, defect type, trigger, origin phase, detection phase, found by (internal or customer), release found, release fixed, root-cause note, linked change.

Escape analysis questions (per defect): what was the defect, where was it introduced, which earlier activity could have found it, why did it not (missing test, wrong oracle, environment gap, requirement gap, reviewer did not know), what systemic change prevents or detects the whole class, and how will we know it worked.

## Verification and acceptance
- Every selected quality characteristic has a measurable requirement and evidence of verification.
- Test strategy traces from risks to test levels and types; highest risks have the strongest checks.
- Gates are objective, owned and rarely waived; waivers recorded with reasons.
- Defect taxonomy is applied consistently (sample checked) and analysed each release.
- Escapes have root causes and systemic actions; actions are verified by later data.
- Metrics include their definitions, data sources and known pitfalls; none is used as an individual performance target.

## Common failure modes
- Quality equated with test count or coverage percentage -> measurable characteristics and risk-based strategy.
- Inverted test pyramid: slow, flaky end-to-end tests carry the load -> push checks down to the cheapest reliable level.
- Defect fields filled inconsistently, so analysis is noise -> few attributes, clear definitions, training, sampling.
- Escape analysis that ends at "human error" or "add a test for this bug" -> ask which class of defect and which process step.
- Metrics turned into targets (bug counts, coverage, deployment frequency) and gamed -> balanced sets, used for learning.
- Quality owned by a separate QA team at the end -> quality built in by the delivery team, with specialists supporting.
- Process documents that nobody follows -> describe actual practice, measure it, improve it.

## Troubleshooting
- Many escapes of one defect type (for example interface or timing): add contract tests or concurrency testing at the boundary that produces them.
- Defects found late with "requirement" origin: improve requirement reviews and example-based acceptance criteria.
- Defect arrival rate not falling near release: the product is not stabilising; reconsider scope or date rather than lowering the bar.
- Severity inflation or deflation: calibrate with examples and a second reviewer.

## Security, reliability and performance
Treat security, reliability, performance and safety as quality characteristics with their own requirements and specialist verification; a green functional suite says nothing about them. Defect data can include customer data and vulnerability details - restrict access and redact.

## Escalation and limitations
Escalate when quality targets conflict with dates or budget, when critical escapes repeat, when gates are bypassed, or when regulated or safety obligations are at stake. This skill does not certify conformity to a management system standard; certification requires accredited audit.

## Expected output
Quality plan or report: selected characteristics with measurable requirements, risk analysis, test strategy by level with entry and exit criteria, gates, defect taxonomy, metric set with definitions and pitfalls, escape analysis findings, improvement actions with owners, current status against objectives and limitations.

## Reference files
- [Quality pipeline tiers](references/quality-pipeline-tiers.md) - baseline, risk-triggered, recommended and optional controls derived from project traits with `e2 quality-plan`, removing controls that add cost without assurance, and keeping expensive controls affordable.
- [Defect taxonomy and escape analysis](references/defect-taxonomy-and-escape-analysis.md) - orthogonal defect attributes, reading distributions, an executed phase-containment calculation, escape analysis procedure and cost of quality.
- [Quality metrics and their pitfalls](references/quality-metrics-and-pitfalls.md) - metric catalogue with definitions, failure modes and safer alternatives; test strategy across levels; quality gates.
- [Completion-claim audit](references/completion-claim-audit.md) - false-green patterns (steps that cannot fail, skipped suites, self-mocking tests, silent fallbacks), per-outcome evidence grading and reporting with counts and denominators.

## Interaction with other skills
Combine with requirements, architecture, safety, security, quality, testing, reliability, lifecycle and human-factors disciplines as relevant. Resolve conflicts using `engineering-decisions`; treat applicable safety and regulatory requirements as hard constraints.

## Agent conduct and safety
- Never present an AI-generated design or calculation as approved professional engineering work.
- Do not change physical systems, production controls, protection settings or safety limits without authorization and qualified review.
- State assumptions, units, tolerances, boundary conditions, standards editions and model limitations.
- Distinguish analysis, simulation, verification, validation and certification.
- Escalate hazards, uncertainty and non-conformance to accountable domain specialists.

## Completion checklist
Before reporting completion, state what was changed or decided, which requirements were addressed, the checks actually performed, relevant evidence, unresolved risks and any follow-up required. If a check was unavailable, say so explicitly.
- [ ] Relevant quality characteristics selected and made measurable.
- [ ] Risk analysis drives the test strategy across levels.
- [ ] Gates objective and owned; waivers recorded.
- [ ] Defect taxonomy defined and consistently applied.
- [ ] Escapes analysed to systemic causes with verified actions.
- [ ] Metrics defined with pitfalls; not used as individual targets.
