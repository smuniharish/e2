---
name: manufacturing-engineering
description: Prepare products and processes for repeatable, safe, cost-effective manufacturing, inspection, assembly, test and lifecycle support. Use when this discipline materially affects the task.
---

# Manufacturing Engineering

## Purpose
Prepare products and processes for repeatable, safe, cost-effective manufacturing, inspection, assembly, test and lifecycle support.

## When to use
Use for product industrialization, process design, tooling, assembly, production testing, supplier transitions and scale-up.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

## Workflow
1. Define product requirements, volume, quality targets, regulatory constraints and production environment.
2. Assess design for manufacturability, assembly, test, service, reliability and supply continuity.
3. Map process steps, critical parameters, material flow, operator tasks and failure modes.
4. Design tooling, fixtures, inspection, calibration, traceability and mistake-proofing.
5. Validate process capability and production test coverage using representative runs.
6. Plan supplier qualification, change notification, incoming inspection and component obsolescence.
7. Monitor yield, scrap, rework, escapes, cycle time and field returns; drive corrective action.

## Decision guidance
- Prototype success does not prove production capability.
- Process capability metrics require stable processes and valid measurement systems.
- Design changes require assessment of tooling, test, supplier and regulatory impact.

## Verification and acceptance
- DFM/DFA review; process FMEA; measurement-system analysis; pilot build; yield and defect data; supplier controls; traceability and change management.

## Common failure modes
- No production test access; unqualified suppliers; unstable process; uncontrolled rework; confusing inspection with process capability; ignoring service and end-of-life.

## Expected output
Manufacturing readiness review, process flow, control plan, test strategy, supplier risk register and pilot-build evidence.

## Evidence and references
- `iso-9001-overview` — see [`evidence/source-registry.yaml`](../../evidence/source-registry.yaml) for scope and caveats.
- `nasa-systems-engineering` — see [`evidence/source-registry.yaml`](../../evidence/source-registry.yaml) for scope and caveats.
- `iso-12100-overview` — see [`evidence/source-registry.yaml`](../../evidence/source-registry.yaml) for scope and caveats.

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
