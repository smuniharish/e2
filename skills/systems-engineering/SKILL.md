---
name: systems-engineering
description: Systematically define, architect, integrate, verify and validate complex systems across hardware, software, people, processes and operations. Use when this discipline materially affects the task.
---

# Systems Engineering

## Purpose
Systematically define, architect, integrate, verify and validate complex systems across hardware, software, people, processes and operations.

## When to use
Use for multidisciplinary products, large programs, infrastructure, aerospace, industrial systems, regulated products and lifecycle engineering.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

## Workflow
1. Define mission, stakeholders, operating context, lifecycle stages and system boundary.
2. Elicit needs and derive measurable stakeholder, system and subsystem requirements.
3. Allocate requirements and responsibilities across hardware, software, operators, suppliers and processes.
4. Manage interfaces, configuration, risks, technical budgets and architecture decisions.
5. Plan integration, verification and validation from the beginning; preserve bidirectional traceability.
6. Control requirements, baselines, changes, anomalies and supplier interfaces.
7. Validate the integrated system in its intended operational context and maintain evidence through retirement.

## Decision guidance
- System requirements are not merely software requirements; include people, operations, environment and sustainment.
- Verification asks whether the system was built to specification; validation asks whether it meets stakeholder needs in context.
- Tailor lifecycle rigor to system criticality, uncertainty and contractual obligations.

## Core practices
- **Must:** Treat the system lifecycle as defined technical and management processes - from concept to disposal - with clear outputs at each stage.
- **Should:** Work from stakeholder needs through requirements, architecture, integration, verification and validation, with technical reviews and trade studies at each gate.
- **Should:** Evaluate architecture against prioritised quality-attribute scenarios, and record sensitivity points, tradeoff points and risks explicitly.

## Verification and acceptance
- Requirements traceability; interface control; integration plan; verification/validation matrix; risk and configuration records; operational acceptance.

## Common failure modes
- Optimizing subsystems independently; interface gaps; requirements without verification method; late integration; uncontrolled baselines; treating simulation as full validation.

## Expected output
System context, stakeholder needs, requirements baseline, architecture, interface register, verification/validation plan and lifecycle risk register.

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
