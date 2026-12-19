---
name: hardware-engineering
description: Design and verify physical electronic or electromechanical hardware with explicit electrical, thermal, mechanical, manufacturing, reliability and lifecycle constraints. Use when this discipline materially affects the task.
---

# Hardware Engineering

## Purpose
Design and verify physical electronic or electromechanical hardware with explicit electrical, thermal, mechanical, manufacturing, reliability and lifecycle constraints.

## When to use
Use for boards, devices, sensors, instruments, embedded platforms, product hardware and hardware/software interfaces.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

## Workflow
1. Define use environment, operating envelope, interfaces, safety requirements, regulatory constraints and service life.
2. Establish electrical, thermal, mechanical, power, signal-integrity, EMC/EMI and environmental budgets.
3. Select components with lifecycle, sourcing, derating, availability, qualification and obsolescence considered.
4. Review schematics, layout, grounding, protection, thermal paths, tolerances and test access.
5. Plan design verification, bring-up, characterization, environmental and reliability tests.
6. Validate manufacturing testability, calibration, traceability, repairability and field update strategy.
7. Manage revisions, component substitutions, supplier changes and production feedback.

## Decision guidance
- A schematic or simulation is not physical verification.
- Component selection must include lifecycle and second-source risk, not only nominal specifications.
- Hardware changes can invalidate firmware, safety, EMC and certification assumptions.

## Core practices
- **Must:** Derive the required safety integrity from hazard analysis, and apply lifecycle activities and verification depth proportional to that integrity level.
- **Must:** Run work as a managed process: plan it, do it, check it against objectives, and act on the results to improve.
- **Should:** Work from stakeholder needs through requirements, architecture, integration, verification and validation, with technical reviews and trade studies at each gate.

## Verification and acceptance
- Design reviews; electrical/thermal analysis; tolerance and derating checks; prototype measurements; EMC/environmental tests; manufacturing test coverage; revision traceability.

## Common failure modes
- Ignoring tolerances; thermal runaway; insufficient protection; obsolete components; poor test access; unreviewed substitutions; treating typical values as guaranteed limits.

## Expected output
Hardware requirements, interface specification, design review, component risk register, verification report and manufacturing handoff.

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
