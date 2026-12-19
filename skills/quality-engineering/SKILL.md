---
name: quality-engineering
description: Plan and assure product and process quality through measurable requirements, prevention, verification, defect learning and lifecycle improvement. Use when this discipline materially affects the task.
---

# Quality Engineering

## Purpose
Plan and assure product and process quality through measurable requirements, prevention, verification, defect learning and lifecycle improvement.

## When to use
Use for software and physical products, manufacturing, supplier quality, test strategy, audits and continuous improvement.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

## Workflow
1. Identify customer needs, applicable standards, critical-to-quality characteristics and acceptance criteria.
2. Translate requirements into process controls, inspection/test methods and traceability.
3. Use risk analysis to prioritize prevention and verification effort.
4. Establish defect classification, root-cause analysis, corrective and preventive action and change control.
5. Measure process and product outcomes with context; distinguish leading and lagging indicators.
6. Audit effectiveness of controls and verify corrective actions prevent recurrence.
7. Maintain evidence, calibration, supplier controls and continuous improvement records.

## Decision guidance
- Quality is designed into processes; inspection alone cannot create quality.
- Metrics need operational definitions and must not incentivize hiding defects.
- A process audit is not proof that every product instance is conforming.

## Core practices
- **Must:** Run work as a managed process: plan it, do it, check it against objectives, and act on the results to improve.
- **Must:** Name the quality characteristics that matter for this product - functional suitability, performance efficiency, compatibility, usability, reliability, security, maintainability, portability - and make each one measurable.
- **Should:** Review for design, functionality, complexity, tests, naming and comments; approve a change once it clearly improves overall code health, even if it is not perfect.

## Verification and acceptance
- Requirements-to-test traceability; control plan; defect escape and recurrence; measurement system validity; corrective-action effectiveness; audit findings.

## Common failure modes
- Metric gaming; superficial root-cause analysis; closing corrective action without effectiveness check; relying only on final inspection; undocumented acceptance criteria.

## Expected output
Quality plan, risk-based verification strategy, defect and corrective-action records, quality metrics and release acceptance evidence.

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
