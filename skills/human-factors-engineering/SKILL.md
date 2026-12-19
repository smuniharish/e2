---
name: human-factors-engineering
description: Design systems around human capabilities, limitations, tasks, context and error recovery so that operation is safe, understandable and effective. Use when this discipline materially affects the task.
---

# Human Factors Engineering

## Purpose
Design systems around human capabilities, limitations, tasks, context and error recovery so that operation is safe, understandable and effective.

## When to use
Use for user interfaces, control rooms, medical/industrial devices, operator workflows, automation, alarms and safety-related interactions.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

## Workflow
1. Identify user groups, roles, skills, environment, workload, stressors and critical tasks.
2. Analyze tasks, decisions, handoffs, foreseeable errors and consequences.
3. Design information presentation, controls, feedback, alarms, affordances and recovery around human cognition and physical capabilities.
4. Evaluate workload, situation awareness, accessibility, ergonomics and automation authority.
5. Test with representative users and realistic environments; include degraded and emergency conditions.
6. Iterate based on observed errors and task performance; document residual use-related risks.

## Decision guidance
- Training cannot reliably compensate for poor interface design.
- Automation should preserve appropriate human understanding and override ability.
- Alarm volume is not safety; prioritize by urgency and actionability.
- Representative users and context matter; designer intuition is insufficient.

## Core practices
- **Must:** Design for effectiveness, efficiency and satisfaction for specified users and contexts, and evaluate with real users iteratively.
- **Must:** Make content perceivable, operable, understandable and robust, and test the success criteria with keyboards and assistive technology, not only automated scanners.
- **Must:** Derive the required safety integrity from hazard analysis, and apply lifecycle activities and verification depth proportional to that integrity level.

## Verification and acceptance
- Task success and error rates; time and workload; alarm comprehension; accessibility; emergency scenario testing; user observation and risk controls.

## Common failure modes
- Overloaded dashboards; alarm fatigue; ambiguous controls; mode confusion; hidden system state; unrealistic usability testing; blaming operators for predictable design errors.

## Expected output
User/task analysis, use-related risk assessment, interface requirements, usability test plan and findings with residual risks.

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
