---
name: human-factors-engineering
description: Design systems around human capabilities, limitations, tasks and context so that operation is safe, effective and recoverable. Covers use specification, hierarchical and perception-cognition-action task analysis, use-error classification and the hierarchy of design controls, formative and validation usability testing, standard questionnaire and workload scoring, situation awareness and automation oversight, alarm philosophy, rationalisation and alarm performance metrics, and error-tolerant interface design. Use for operator interfaces, control rooms, medical or industrial devices, alarms, automation and any safety-related interaction.
---

# Human Factors Engineering

## Purpose
Make sure the people who will use a system can do so safely and effectively in their real environment, by analysing their tasks, designing the interface to prevent, reveal and recover from foreseeable use errors, and validating the design with representative users before it is relied on.

## When to use
- Designing or changing operator interfaces, control rooms, dashboards for time-critical decisions, device user interfaces, labels and instructions.
- Designing or reviewing an alarm or alerting system, or investigating alarm floods and alert fatigue.
- Introducing automation or decision support that changes what the human must monitor or decide.
- Incidents or near misses attributed to "human error" or "operator error".
- Regulated products where use-related risk must be analysed and usability validated.

## Scope and non-goals
| Task signal | Specialist skill |
|---|---|
| Conformance to accessibility success criteria, assistive technology | `accessibility-engineering` |
| Hazard analysis, integrity levels, safety cases | `safety-critical-engineering` |
| Web or mobile interface implementation | `frontend-engineering`, `mobile-engineering` |
| User research for product discovery and prioritisation | `product-management` |
| Turning findings into verifiable requirements | `requirements-engineering` |
| Statistical analysis of test results | `statistical-analysis` |
| Operational alerting for software services (paging, on-call) | `observability-engineering` |

This skill does not certify regulatory conformance; it produces analysis and evidence for qualified human-factors professionals and accountable reviewers.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

Specifically: user groups and their characteristics, use environments, intended use and foreseeable misuse, the full user interface (including labels, instructions and training), known use-related hazards, complaint and incident history, existing alarm lists and logs, and the regulatory pathway if any.

## Key concepts
- **Use specification.** Users, tasks, environment and intended use; the frame for everything else.
- **Critical task.** A task whose incorrect performance or omission could cause serious harm or compromise the purpose of the system; it must be covered in validation testing.
- **Use error.** An action or lack of action that differs from what the designer intended or the user expected; classified as slips, lapses, mistakes, mode errors and violations. "Use error" deliberately avoids blaming the user.
- **Hierarchy of controls.** Eliminate by design, then guard (constraints, forcing functions), then detect and recover, then inform (labels, training). Lower levels are weaker.
- **Formative vs validation evaluation.** Formative evaluations find problems to fix during design; validation (summative) testing shows the final design is safe and effective for critical tasks with representative users, training and environment.
- **Workload.** The demand a task places on the person relative to capacity; both overload and underload degrade performance. Measured with multidimensional subjective scales plus performance measures.
- **Situation awareness.** Perceiving relevant state, understanding it and projecting what happens next.
- **Alarm.** An indication of an abnormal condition requiring a timely operator response; anything else is an event, status or advisory.
- **Rationalisation.** Justifying each alarm with cause, consequence, required action, time to respond, priority and set point.

## Workflow
1. Write the use specification: user groups, characteristics, use environments, intended use, foreseeable misuse and the full interface.
2. Analyse tasks hierarchically; for each step record information needed, decision, action, feedback and time available; identify critical tasks from consequence, frequency and time pressure.
3. For critical tasks, analyse perception, cognition and action demands and list foreseeable use errors with their consequences; feed them into the use-related risk analysis.
4. Choose design controls for each significant use error, preferring elimination and constraints over warnings and training; record which control addresses which error.
5. For alarms and alerts, write or check the alarm philosophy, rationalise each alarm (remove those without a required action), assign priority from consequence and response time, and design deadbands, delays and state-based suppression.
6. Design for error tolerance and situation awareness: visible system and automation state, meaningful confirmations, undo, consistent layouts, safe defaults and numeric-entry safeguards.
7. Run formative evaluations early and repeatedly (expert review, walkthroughs, small usability tests); fix root causes in the interface and re-test.
8. Plan and run validation testing of critical tasks with representative users, realistic training and environment; record use errors, close calls and difficulties, and debrief participants on causes.
9. Measure workload and satisfaction with standard instruments and compare designs or baselines; measure alarm performance from logs against the philosophy's targets.
10. Document residual use-related risks, the evidence for each control, and the accountable acceptance; plan post-release monitoring of complaints, incidents and alarm performance.

## Decision guidance

### Which evaluation now?
| Stage | Method | Why |
|---|---|---|
| Concept | Field observation, contextual inquiry, task analysis | Understand real work before designing |
| Early design | Expert review, cognitive walkthrough, paper or low-fidelity tests | Cheap removal of obvious problems |
| Iterative design | Formative usability tests with small groups per round | Find and fix problems, observe causes |
| Final design | Validation test of all critical tasks | Evidence that residual use-related risk is acceptable |
| In service | Incident and complaint analysis, alarm metrics, field studies | Detect what testing missed |

### Fix the design or train the user?
Training cannot reliably compensate for a design that invites errors, especially under stress, fatigue or interruption. Choose training only for residual risks after design controls, and verify that trained users then succeed in testing.

### Add an alarm?
Add one only if there is an abnormal condition, a defined operator action, enough time to take it, and no better automatic protection. Otherwise log it, show it as status, or automate the response. Every added alarm costs attention for every other alarm.

### How much automation?
Automate when the task is well-defined and humans perform it poorly (vigilance, fast precise control); keep humans in the loop when judgement, unusual situations or accountability require it. Whatever the split, the human must be able to see what the automation is doing and take over with enough time and context.

## Core practices
- **Must:** Follow a human-centred design process: specify users, tasks and contexts of use, derive user requirements from them, and evaluate designs iteratively with representative users against effectiveness, efficiency and satisfaction.
- **Must:** Manage alarms across a lifecycle governed by a written philosophy: rationalise every alarm to a required operator action, set priority from consequence and response time, and monitor alarm rates, floods, chattering and stale alarms against targets with management of change.
- **Should:** Analyse use-related risk by identifying critical tasks and foreseeable use errors, prefer design controls over labelling and training, and validate critical tasks with representative users, training and environments before release.
- **Should:** Measure workload with a multidimensional subjective scale (mental, physical and temporal demand, performance, effort, frustration) alongside task performance, and use it comparatively between designs or conditions.

## Implementation patterns

Use-error record (one per significant potential use error):
```text
Task / step: 2.2 Enter dose rate (critical)
Potential use error: decimal slip (5.0 entered as 50); mg/h vs mg/kg/h confusion
Consequence: ten-fold overdose; severe harm
Cause (PCA): cognition - unit not visible on entry screen; action - small decimal key
Controls: drug library hard and soft limits; units shown on entry and confirmation; no trailing zeros
Control type: guard + detect (not training)
Evidence: formative round 2 - 0/8 decimal errors after change (round 1: 2/8)
Validation: covered in critical-task scenario 4
Residual risk: soft-limit override possible; accepted by clinical safety lead
```

Alarm rationalisation record: tag, description, cause, consequence of no action, operator action, maximum time to respond, priority, set point, deadband, on and off delays, suppression conditions, owner, review date.

## Verification and acceptance
- Use specification and critical task list exist and are traceable to the risk analysis.
- Each significant use error has a recorded control and evidence that the control works in testing.
- Validation testing covered every critical task with representative users, training and environment; each use error and close call has a root cause and disposition.
- Scores (satisfaction, workload) are computed correctly, reported with sample sizes, and used comparatively; no score overrides an observed critical use error.
- Every alarm is rationalised; alarm metrics computed from logs meet the philosophy's targets or have an improvement plan.
- Residual use-related risks are documented and accepted by the accountable person.

## Common failure modes
- Blaming the operator ("human error") for predictable design-induced errors -> analyse the interface and work context.
- Testing with colleagues, designers or expert users only -> recruit representative users for each group.
- Unrealistic test conditions (quiet room, no interruptions, fresh training) -> simulate the real environment and training decay.
- Warnings and training used as the primary control -> eliminate or constrain first.
- "Are you sure?" confirmations that become reflexes -> confirm with a consequence summary, or provide undo.
- Alarm floods, chattering and standing alarms; most alarms high priority -> rationalisation, deadbands, suppression, priority distribution review.
- Hidden or silent mode changes, especially in automation -> persistent mode indication and announced transitions.
- Overloaded displays where critical information competes with everything else -> prioritise by task and urgency.
- Satisfaction scores treated as proof of safety -> critical-task performance is the evidence.

## Troubleshooting
- Same use error persists after a redesign: the root cause is probably elsewhere (mental model, workflow, environment) - observe in context and debrief users.
- Operators ignore an alarm: check its false or nuisance rate, whether an action exists, and whether it floods with others.
- Users build workarounds: treat them as requirements signals, not violations to punish.
- Large spread in workload scores: look for subgroups (experience, shift, environment) before averaging.
- Critical task fails in validation testing: do not argue the result away or retest the same design with coached users; analyse root cause, change the design (or the labelling and training only if design change is not practicable and the residual risk is accepted by the risk owner), update the risk file and repeat validation for the affected tasks.
- An alarm rationalisation change increases missed events: revert through the management-of-change record, which should keep the previous setpoint and priority, then reassess.

## Security, reliability and performance
Security controls (authentication, timeouts, lockouts) are interaction designs too: make them usable in the real environment, including emergencies, or people will bypass them. Response-time and reliability problems become human-factors problems when they create uncertainty about system state. Usability-test recordings contain personal data: obtain consent, minimise and protect them.

## Escalation and limitations
Escalate to qualified human-factors professionals and the accountable safety or clinical lead when critical tasks fail in testing, when use-related risks may cause serious harm, when regulatory submissions depend on the evidence, or when alarm changes affect protective functions. Alarm benchmark figures and regulatory expectations come from domain standards and guidance that change; confirm the current edition for the jurisdiction. Freshness: medical-device human-factors guidance and alarm-management benchmarks; last reviewed 2026-12.

## Expected output
Use specification, task analysis with critical tasks, use-error and control records, interface or alarm requirements, alarm rationalisation and metrics where relevant, formative findings with design changes, validation protocol and results, workload and satisfaction scores with sample sizes, residual use-related risks and required qualified approvals.

## Reference files
- [Task analysis and usability testing](references/task-analysis-and-usability-testing.md) - use specification, hierarchical and perception-cognition-action analysis, use-error classes and controls, evaluation methods, test planning, executed questionnaire and workload scoring, situation awareness and reporting.
- [Alarm and error-tolerant design](references/alarm-and-error-tolerant-design.md) - alarm lifecycle, rationalisation, priority distribution, performance benchmarks with an executed alarm-log analysis, presentation rules, error-tolerant interface principles and automation oversight.
- [Visual artefact design and QA](references/visual-artefact-qa.md) - composition checklist, render-and-inspect before delivery, slide narrative and safe presentation-file edits, theme tokens with preview and consent, evidence labels and accessible handoff.
- Related: [Visual design and fidelity](../frontend-engineering/references/visual-design-and-fidelity.md) section 8 - review rubric for interface changes.

## Interaction with other skills
Combine with requirements, architecture, safety, security, quality, testing, reliability, lifecycle and human-factors disciplines as relevant. Resolve conflicts using `engineering-decisions`; treat applicable safety and regulatory requirements as hard constraints.

## Agent conduct and safety
- Never present an AI-generated design or calculation as approved professional engineering work.
- Do not change physical systems, production controls, protection settings or safety limits without authorization and qualified review.
- State assumptions, units, tolerances, boundary conditions, standards editions and model limitations.
- Distinguish analysis, simulation, verification, validation and certification.
- Escalate hazards, uncertainty and non-conformance to accountable domain specialists.

## Completion checklist
Report the design or analysis scope, applicable requirements, assumptions, calculations or tests actually performed, evidence, unresolved risks and required qualified approvals.
- [ ] Use specification and critical tasks documented.
- [ ] Use errors analysed with design controls preferred over training and warnings.
- [ ] Formative findings fixed at root cause and re-tested.
- [ ] Critical tasks validated with representative users, training and environment.
- [ ] Alarms rationalised and alarm metrics checked against targets where relevant.
- [ ] Residual use-related risks documented with required approvals.
