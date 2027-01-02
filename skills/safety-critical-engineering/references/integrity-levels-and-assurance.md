# Integrity Levels, Safety Cases and Assurance

This reference explains, at a conceptual level, how the major functional-safety frameworks scale rigour to risk, how a safety case is argued, and what independence and tool qualification mean. It is orientation for engineers and agents, **not** a substitute for the standards themselves, which are paywalled and must be read in the edition required by the project, nor for qualified safety assessors. Numeric bands below are reproduced from general professional knowledge and must be checked against the governing edition.

Freshness: the generic functional-safety standard's third edition was at final draft (FDIS) stage in late 2026, with publication forecast for early 2027, and will replace the 2010 edition; the automotive standard's 2018 edition is current with a third edition at draft international standard ballot; the airborne software guidance is the 2011 edition with its supplements; last reviewed 2026-12. Always confirm which edition the contract, regulator or certification basis names.

## 1. How the frameworks scale rigour

| Framework (domain) | Level scale | How the level is determined | What the level drives |
|---|---|---|---|
| Generic functional safety for electrical, electronic and programmable systems (the basis for process, machinery, rail and other sector standards) | SIL 1 (lowest) to SIL 4 | Risk reduction required from a safety function, from hazard and risk analysis (risk graphs, layers of protection analysis, quantitative targets) | Target failure measure, architectural constraints (hardware fault tolerance, safe failure fraction), systematic capability, techniques and measures, independence of assessment |
| Road vehicles (automotive functional safety) | QM, then ASIL A (lowest) to ASIL D | Hazard analysis and risk assessment rating each hazardous event by severity (S0-S3), exposure (E0-E4) and controllability (C0-C3) | Safety goals and requirements, methods tables for design and verification, hardware metrics, confirmation measures |
| Airborne software (guidance recognised by aviation authorities) | Level A (catastrophic) to Level E (no safety effect) | System safety assessment of the failure condition the software can cause or contribute to | Number of objectives, which must be met with independence, structural coverage criteria |

### Generic functional safety - target failure measures (verify against the edition in use)
| SIL | Low-demand mode: average probability of dangerous failure on demand | High-demand or continuous mode: average frequency of dangerous failure per hour |
|---|---|---|
| 4 | 1e-5 to below 1e-4 | 1e-9 to below 1e-8 |
| 3 | 1e-4 to below 1e-3 | 1e-8 to below 1e-7 |
| 2 | 1e-3 to below 1e-2 | 1e-7 to below 1e-6 |
| 1 | 1e-2 to below 1e-1 | 1e-6 to below 1e-5 |

Boundaries of applicability:
- These targets apply to random hardware failures of a safety function. **Software has no failure rate in this sense**; for software and other systematic faults, the level determines the rigour of the development process (systematic capability), not a probability.
- A SIL belongs to a safety function, not to a product in general. "SIL 3 certified component" means the component can be used in a SIL 3 function only if its safety manual's conditions are met.

### Automotive - ASIL determination
- Each hazardous event (hazard in an operational situation) is rated for severity, exposure and controllability. Combinations map to QM or ASIL A-D through the standard's table: the highest ratings in all three give ASIL D; lowering any one by a class typically lowers the ASIL by one.
- An S0, E0 or C0 rating means no ASIL is assigned for that event.
- ASIL decomposition allows a requirement to be split across sufficiently independent elements (for example ASIL D into ASIL B(D) + ASIL B(D)), but only with demonstrated independence and freedom from interference; the "(D)" keeps the original level for the system-level activities.

### Airborne software - levels and structural coverage
| Level | Failure condition | Structural coverage expected at the highest rigour applicable |
|---|---|---|
| A | Catastrophic | Modified condition/decision coverage (each condition shown to independently affect the decision), plus decision and statement coverage |
| B | Hazardous | Decision coverage plus statement coverage |
| C | Major | Statement coverage |
| D | Minor | No structural coverage objective; requirements-based testing |
| E | No safety effect | Guidance does not apply |

Coverage is measured from **requirements-based tests**; coverage gaps reveal missing requirements, dead code or deactivated code, each of which must be resolved, not covered by ad-hoc tests. Supplements address tool qualification, model-based development, object-oriented technologies and formal methods (which can replace some testing objectives when justified).

## 2. Safety cases

A safety case is a structured argument, supported by evidence, that a system is acceptably safe for a specific use in a specific environment. Its value comes from making the reasoning explicit and reviewable.

### Goal Structuring Notation (GSN) elements
| Element | Meaning |
|---|---|
| Goal | A claim to be supported ("Pump infusion function is acceptably safe in ward use") |
| Strategy | How a goal is broken into sub-goals ("Argument over each identified hazard") |
| Solution | Evidence (test report, analysis, review record) |
| Context | Scope, definitions, operating environment, referenced documents |
| Assumption | Something taken as true without further support in this argument |
| Justification | Why a strategy or claim is reasonable |
| Undeveloped | Marker for a claim not yet supported |

Text form of a small fragment:
```text
G1  Infusion function is acceptably safe for adult ward use        [C1: intended use, ward environment]
 S1  Argument over all hazards in hazard log v12                    [J1: hazard log reviewed by independent assessor]
  G2  H-1 (air delivered to patient) is mitigated
   S2  Argument over prevention and detection
    G3  Air-in-line sensor detects air above threshold               -> Sn1 sensor verification report
    G4  Pump stops within 200 ms of detection                        -> Sn2 timing test results, Sn3 WCET analysis
  G5  H-2 (over-infusion) is mitigated                               (undeveloped)
 S3  Argument over confidence in the evidence
  G6  Test environment is representative                             -> Sn4 configuration audit
```

Practices:
- Argue over hazards and over the confidence in each piece of evidence (assurance claim points: is the evidence trustworthy, complete, applicable?).
- Make assumptions and context explicit; they are where real-world operation diverges.
- Look for counter-evidence deliberately (defeaters): field incidents, anomalies, review findings.
- Use patterns for recurring argument shapes; check modular arguments at interfaces.
- Keep the case alive: update with design changes, field data and incidents.
- Typical weaknesses: arguments that restate process compliance ("we followed the standard") instead of arguing product safety; evidence that does not support the claim it is attached to; undeveloped goals hidden in large diagrams.

## 3. Independence

Rigour increases with integrity level through **independence**: verification, assessment or audit performed by people (and sometimes organisations) separate from those who did the work.

- Typical gradations: a different person; a different team or department; a different organisation. Higher levels require more separation, and some activities (for example functional safety assessment at the highest levels) require organisational independence.
- Independence covers management and budget pressure too, not just a different name on the review.
- An AI agent is not an independent assessor and cannot provide the independence the standards require; it can help prepare material for qualified reviewers.

## 4. Tool qualification

A tool needs qualification when it can insert errors into the product, or fail to detect them, and its output is not otherwise verified.

| Framework | Concept |
|---|---|
| Generic functional safety | Offline support tools classified T1 (no influence on executable), T2 (verification tools that could fail to detect a defect), T3 (tools that can directly introduce errors, such as compilers); higher classes need evidence of suitability (validation, proven in use, assessment) |
| Automotive | Tool confidence level (TCL1-3) from tool impact (can it introduce or fail to detect errors) and tool error detection (likelihood the error would be caught); TCL2-3 require qualification methods (increased confidence from use, process evaluation, validation, development per a safety standard) |
| Airborne | Tool qualification levels (TQL-1, most rigorous, to TQL-5) determined from the software level and whether the tool's output is part of the airborne software or used to eliminate or automate verification activities; guided by a dedicated tool qualification supplement |

Practical implications for software teams:
- Compilers, code generators, static analysers used to claim credit, coverage tools, test frameworks, model checkers and build tools all need a classification decision.
- Pin tool versions and configurations; qualification applies to a specific version and usage.
- AI coding assistants are tools that can introduce errors: their output must be fully verified by the qualified process, or the use must be justified and controlled under the applicable standard.

## 5. Security as a safety concern

Security threats can cause hazards (manipulated sensor data, unauthorised commands). Treat threat analysis and secure development as inputs to hazard analysis, keep both analyses linked, and ensure security patches go through safety impact analysis. See `security-engineering`.

## 6. What an agent can and cannot do here

Can: prepare hazard log drafts, traceability matrices, FTA computations, STPA tables, GSN skeletons, coverage analyses and checklists for review; find gaps and inconsistencies; explain concepts.

Cannot: assign final integrity levels, accept residual risk, act as independent reviewer or assessor, claim compliance or certification, or interpret a standard's clauses authoritatively without the text and a qualified person.
