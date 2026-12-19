---
name: robotics-control-engineering
description: Design robotic and control systems that interact safely and predictably with physical environments under sensing, actuation, timing and uncertainty constraints. Use when this discipline materially affects the task.
---

# Robotics Control Engineering

## Purpose
Design robotic and control systems that interact safely and predictably with physical environments under sensing, actuation, timing and uncertainty constraints.

## When to use
Use for robots, autonomous systems, industrial control, motion systems, drones, manipulators and cyber-physical systems.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

## Workflow
1. Define operational design domain, mission, hazards, human interaction and fail-safe states.
2. Model plant dynamics, actuators, sensors, sampling, latency, noise, uncertainty and environmental limits.
3. Specify control objectives, stability margins, constraints, collision boundaries and degraded modes.
4. Separate perception, planning, control, safety supervision and actuation authority.
5. Validate algorithms in simulation, then software/hardware-in-loop and controlled real-world trials.
6. Test sensor failure, actuator saturation, communication loss, timing jitter, calibration drift and emergency stop.
7. Monitor field behavior and control configuration, calibration and software versions.

## Decision guidance
- Simulation is necessary but not sufficient for physical safety.
- A learned perception component must not bypass independent safety limits.
- Stability and safety claims require domain-specific analysis and qualified review.

## Core practices
- **Must:** Derive the required safety integrity from hazard analysis, and apply lifecycle activities and verification depth proportional to that integrity level.
- **Must:** Identify hazards, estimate and evaluate risk, then reduce it in order: inherently safe design, safeguards, then information for use.
- **Should:** Work from stakeholder needs through requirements, architecture, integration, verification and validation, with technical reviews and trade studies at each gate.

## Verification and acceptance
- Model assumptions; stability/robustness analysis; timing budgets; simulation and HIL tests; hazard tests; emergency-stop validation; operational envelope evidence.

## Common failure modes
- Unmodeled dynamics; sensor calibration drift; unsafe fallback; latency-induced instability; actuator saturation; testing only nominal paths; uncontrolled autonomous deployment.

## Expected output
Operational design domain, system model, control requirements, hazard analysis, simulation/HIL results and supervised deployment plan.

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
