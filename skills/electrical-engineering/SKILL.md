---
name: electrical-engineering
description: Design and verify electrical and power systems with explicit load, protection, insulation, grounding, thermal, EMC, fault and regulatory requirements. Use when this discipline materially affects the task.
---

# Electrical Engineering

## Purpose
Design and verify electrical and power systems with explicit load, protection, insulation, grounding, thermal, EMC, fault and regulatory requirements.

## When to use
Use for power distribution, electronics, electrical installations, motor drives, battery systems, protection and industrial equipment.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

## Workflow
1. Define voltage/current ranges, load profiles, fault levels, environment, grounding and applicable codes.
2. Model power flow, losses, thermal rise, transient behavior, protection coordination and fault scenarios.
3. Select conductors, insulation, switching, protection and components with derating and service conditions.
4. Review grounding/bonding, isolation, creepage/clearance, arc/short-circuit risk and EMC.
5. Perform calculations and simulations with documented assumptions and validated models.
6. Test under normal, overload, fault, transient and environmental conditions using qualified procedures.
7. Document schematics, panel layouts, protective settings, maintenance and lockout/tagout requirements.

## Decision guidance
- Electrical safety and code compliance require qualified local engineering review.
- Nominal ratings do not guarantee suitability under fault, transient or thermal conditions.
- Protection coordination and grounding must be assessed at system level.

## Core practices
- **Must:** Derive the required safety integrity from hazard analysis, and apply lifecycle activities and verification depth proportional to that integrity level.
- **Must:** Run work as a managed process: plan it, do it, check it against objectives, and act on the results to improve.
- **Should:** Work from stakeholder needs through requirements, architecture, integration, verification and validation, with technical reviews and trade studies at each gate.

## Verification and acceptance
- Applicable code/standard mapping; load and fault calculations; protection coordination; insulation and grounding review; test certificates; commissioning records.

## Common failure modes
- Undersized conductors; inadequate fault protection; incorrect grounding; thermal overload; unsafe isolation; ignoring harmonics or transient conditions.

## Expected output
Electrical design basis, calculations, schematics, protection study, inspection/test records and commissioning documentation.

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
