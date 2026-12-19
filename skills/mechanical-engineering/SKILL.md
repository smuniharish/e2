---
name: mechanical-engineering
description: Engineer mechanical structures and mechanisms against loads, materials, tolerances, fatigue, thermal effects, manufacturability and safe operation. Use when this discipline materially affects the task.
---

# Mechanical Engineering

## Purpose
Engineer mechanical structures and mechanisms against loads, materials, tolerances, fatigue, thermal effects, manufacturability and safe operation.

## When to use
Use for mechanical components, enclosures, mechanisms, structures, thermal systems, CAD/CAE and product design.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

## Workflow
1. Define functional requirements, load cases, boundary conditions, environment, duty cycle and design life.
2. Select materials and processes using strength, fatigue, corrosion, temperature, wear, availability and lifecycle constraints.
3. Establish geometry, tolerances, fits, interfaces, surface finish and assembly/service requirements.
4. Perform appropriate hand calculations and validated simulation (FEA/CFD/thermal) with mesh and model sensitivity checks.
5. Assess failure modes, factors of safety, fatigue, vibration, buckling, thermal expansion and human interaction.
6. Prototype and test critical assumptions; correlate simulation with measured behavior.
7. Document drawings, revisions, inspection criteria, manufacturing process and maintenance needs.

## Decision guidance
- Simulation quality depends on boundary conditions, material models, mesh, solver and validation.
- Factors of safety and acceptance criteria must come from applicable codes and qualified engineering judgment.
- Design for manufacturing and inspection, not only nominal CAD geometry.

## Core practices
- **Must:** Identify hazards, estimate and evaluate risk, then reduce it in order: inherently safe design, safeguards, then information for use.
- **Must:** Separate verification (solving the equations right) from validation (solving the right equations), and quantify uncertainty against experimental data.
- **Should:** Work from stakeholder needs through requirements, architecture, integration, verification and validation, with technical reviews and trade studies at each gate.

## Verification and acceptance
- Load-case traceability; material certificates; tolerance analysis; simulation verification/validation; prototype test correlation; inspection and revision records.

## Common failure modes
- Wrong boundary conditions; unmodeled fatigue; tolerance stack-up; unsuitable material; ignoring corrosion or thermal effects; treating FEA output as proof.

## Expected output
Design requirements, calculations, CAD/drawings, material and tolerance rationale, analysis report and physical verification evidence.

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
