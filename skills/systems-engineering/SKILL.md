---
name: systems-engineering
description: Engineer complex multidisciplinary systems across their life cycle - mission and concept of operations, stakeholder needs, requirements flow-down and allocation, architecture and trade studies, interface control, technical budgets and margins, risk and configuration management, integration, verification and validation planning, and milestone technical reviews with entry and exit criteria. Use when defining or decomposing a system, writing or reviewing requirements and interface documents, running a trade study, planning integration and V&V, preparing a technical review, or diagnosing integration problems between hardware, software, people and operations.
---

# Systems Engineering

## Purpose
Make a system of many parts - hardware, software, people, procedures, facilities and suppliers - deliver what its stakeholders need, within cost, schedule and risk, from concept to disposal. The skill gives an agent the artefacts, decision methods and review gates that keep requirements traceable, interfaces controlled, budgets honest and verification planned from the start.

## When to use
- Starting a new system, major upgrade or system-of-systems integration.
- Writing or reviewing concept of operations, requirements, interface control documents or verification matrices.
- Running architecture trade studies or technology selection with multiple criteria.
- Managing technical budgets (mass, power, data, latency, cost, reliability) and margins.
- Planning integration, verification and validation, or preparing milestone reviews.
- Diagnosing integration failures that cross discipline or supplier boundaries.

## Scope and non-goals
- Covers life-cycle processes, requirements engineering at system level, architecture, interfaces, budgets, technical management, integration and V&V.
- Detailed requirement elicitation and writing technique belongs to `requirements-engineering`; software architecture evaluation to `architecture-engineering`; decision records to `engineering-decisions`.
- Discipline design belongs to `electrical-engineering`, `hardware-engineering`, `mechanical-engineering`, `embedded-systems` and others; safety integrity to `safety-critical-engineering`; human-system integration to `human-factors-engineering`.
- Schedule and cost control belong to `project-program-management`.
- Out of scope: approving milestone reviews, accepting contractual deliverables or waiving requirements on behalf of the authority.

## Required inputs and context
- Mission or business objective, stakeholders and their needs, constraints (cost, schedule, regulation, legacy, policy).
- Operational scenarios, environment, life-cycle stages and expected service life.
- Existing requirements, architecture, interface documents, risk register, configuration baselines and review history.
- Contractual or organisational life-cycle model and review gates; tailoring decisions already made.
- Criticality and consequence of failure, which set the rigour level.

## Key concepts
- **Life-cycle stages**: concept, development, production, utilisation, support and retirement; each stage has decision gates with defined outputs.
- **Technical processes**: stakeholder needs definition, requirements definition, architecture definition, design definition, analysis, implementation, integration, verification, transition, validation, operation, maintenance and disposal.
- **Technical management processes**: planning, assessment and control, decision management, risk management, configuration management, information management, measurement and quality assurance.
- **Concept of operations (ConOps)**: how the system will be used, by whom, in which scenarios and environments; the basis for validation.
- **Requirement quality**: necessary, unambiguous, verifiable, feasible, singular, implementation-free, with rationale and a verification method. Use "shall" for requirements, "will" for facts, "should" for goals.
- **Flow-down and allocation**: system requirements decompose into subsystem requirements; budgets allocate to elements; each child traces to a parent and every parent is fully covered.
- **Interfaces**: physical, electrical, data, software, thermal, human and organisational boundaries; each has an owner on both sides and a controlled definition.
- **Technical performance measures (TPMs)**: tracked parameters (mass, power, latency) with current estimate, allocation, contingency and margin over time.
- **Verification**: built right against the specification by inspection, analysis, demonstration or test. **Validation**: right system for the stakeholder need in its operational context.
- **Configuration baselines**: functional (system requirements), allocated (element requirements) and product (build definition); changes go through a control board.
- **Technical reviews**: milestone events with entry criteria, evidence and exit criteria (for example requirements, preliminary design, critical design, test readiness, operational readiness reviews).

## Workflow
1. **Frame the mission and boundary.** Objectives, stakeholders, operational scenarios, environment, external systems and what is out of scope; write the ConOps.
2. **Elicit and baseline stakeholder needs.** Convert needs into measurable stakeholder requirements with rationale and validation criteria.
3. **Derive system requirements.** Functional, performance, interface, environmental, safety, security, reliability, maintainability, human and regulatory requirements, each with a verification method.
4. **Define candidate architectures.** Functional decomposition, logical and physical architecture; generate at least two credible alternatives.
5. **Run trade studies.** Criteria derived from requirements and risk, weights agreed with stakeholders before scoring, sensitivity analysis on weights and scores, decision recorded.
6. **Allocate and flow down.** Allocate requirements and budgets to elements (hardware, software, people, procedures, suppliers); maintain bidirectional traceability.
7. **Define and control interfaces.** Interface register, interface requirements and control documents with owners, versions and verification of both sides.
8. **Manage budgets, margins and risk.** Track TPMs with contingency; maintain a risk register with likelihood, consequence, mitigation and trigger; escalate breaches.
9. **Plan integration and V&V early.** Integration sequence, test environments and simulators, verification matrix (requirement, method, level, success criteria, facility) and validation plan tied to ConOps scenarios.
10. **Run technical reviews.** Hold each review only when entry criteria are met; record findings, actions and the decision; do not let schedule pressure redefine exit criteria silently.
11. **Integrate and verify incrementally.** Integrate in planned steps, verify each interface and requirement, and manage anomalies and deviations formally.
12. **Validate and transition.** Validate in operational or representative conditions with real users; transition with training, support, spares and documentation; plan for disposal.

## Decision guidance
| Situation | Guidance |
|---|---|
| Rigour level | Scale formality to consequence, novelty, size and contract; document tailoring decisions and who approved them |
| Verification method | Test when feasible and decisive; analysis when testing is impossible or uneconomic and models are validated; demonstration for observable functional behaviour; inspection for physical attributes and documents |
| Trade study method | Weighted scoring for transparency; pairwise comparison to set weights when stakeholders disagree; always run sensitivity analysis; use cost-effectiveness when cost is not a criterion but a constraint |
| Margins | Hold larger contingency early and release it as design maturity grows; a negative margin is a risk to escalate, not a number to hide |
| Requirements volatility | Baseline early but control changes; track volatility as a TPM of the requirements process |
| Model-based vs document-based | Models help consistency and impact analysis on complex systems; they still need review and configuration control |

- A requirement without a verification method is not finished.
- Optimise the system, not the subsystem: a subsystem saving that moves cost or risk elsewhere is not a saving.
- If two interfaces owners disagree, the interface document and the change board decide, not the louder team.

## Core practices
- **Should:** Work from stakeholder needs through requirements, architecture, integration, verification and validation, with technical reviews and trade studies at each gate.
- **Must:** Treat the system lifecycle as defined technical and management processes - from concept to disposal - with clear outputs at each stage.
- **Should:** Evaluate architecture against prioritised quality-attribute scenarios, and record sensitivity points, tradeoff points and risks explicitly.
- **Should:** Plan verification and validation as continuous activities across the life cycle, choosing inspection, analysis, demonstration or test per requirement and producing objective evidence for each.

## Implementation patterns
Requirement record (one per requirement):
```text
ID: SYS-PWR-012
Text: The payload power subsystem shall supply at least 180 W continuous to the instrument bus at end of life.
Rationale: Instrument peak mode plus 10 percent growth allowance.
Parent: STK-OPS-004   Children: EPS-012, EPS-013
Verification: Analysis (end-of-life power model) and Test (acceptance at beginning of life)
Owner: Power lead   Status: Baselined rev C
```

Verification matrix columns: requirement ID, method (I/A/D/T), level (system, subsystem, unit), success criteria, facility or model, responsible, status, evidence link.

Interface register columns: interface ID, side A owner, side B owner, type, governing document and version, open issues, verification status.

Worked examples (trade study with sensitivity, budget with contingency, reliability allocation, review criteria) are in the reference file.

## Verification and acceptance
- Every stakeholder need traces to at least one system requirement; every system requirement traces to a need or a justified derived requirement.
- Every requirement has a verification method, level and success criteria; the matrix shows status and evidence.
- Interface register complete, with owners and current versions; no unowned interfaces.
- TPMs reported with current estimate, allocation and margin trends; breaches have actions.
- Trade studies document criteria, weights set before scoring, scores with rationale, sensitivity and decision.
- Each milestone review has published entry and exit criteria and recorded closure of actions.
- Validation evidence derives from ConOps scenarios with representative users and environments.

## Common failure modes
- **Requirements without verification methods** -> untestable claims late in the programme -> assign method and criteria at writing time.
- **Interface gaps** -> integration failures between suppliers -> interface register with two-sided ownership and early interface tests.
- **Subsystem optimisation** -> system cost or risk rises -> evaluate changes at system level.
- **Hidden margin** -> teams pad estimates; system appears over budget or margin is consumed silently -> explicit contingency and margin tracking.
- **Late integration** -> big-bang failures -> incremental integration with simulators and emulators.
- **Trade study rigged after the fact** -> weights tuned to a favourite -> agree weights first and show sensitivity.
- **Reviews held to schedule, not readiness** -> defects pass gates -> enforce entry criteria.
- **Simulation treated as full validation** -> operational surprises -> validate with real users and conditions where possible.

## Troubleshooting
- Integration failure: compare both sides against the controlled interface version; check for undocumented assumptions (timing, units, endianness, grounding, tolerances).
- Requirements churn: trace changes to stakeholder or technical causes; check whether needs were validated.
- Budget breach: find the largest contributors, check estimate maturity, and evaluate design options at system level before taking margin from others.
- Verification failure: stop the affected test sequence, make the article and facility safe, preserve data and configuration state, and raise a nonconformance. Disposition is rework, redesign, retest or a deviation or waiver request; only the requirement owner's authority can approve the latter two. Re-run regression verification on every requirement the fix could touch. Treat destructive or life-limited tests (qualification units, one-shot devices, limited cycles) as irreversible: confirm procedure, configuration and test readiness review approval before starting.
- Integration step fails: return to the last verified configuration baseline rather than debugging on a partially integrated build.

## Escalation and limitations
- Decisions affecting safety, mission success, contract scope or regulatory compliance belong to the accountable authority and qualified engineers.
- Escalate negative margins, unresolved interface conflicts, unverifiable requirements and review exit criteria that cannot be met.
- This skill cannot approve reviews, accept deliverables, waive requirements or certify systems.
- Technical data packages, interface documents and test results can be proprietary, classified or export-controlled; confirm their marking and the recipient's authorisation with the programme's security or trade-compliance owner before sharing them with suppliers or external tools.

## Expected output
ConOps; stakeholder and system requirements with traceability; architecture description and trade study reports; interface register and control documents; TPM and margin reports; risk register; integration plan; verification matrix and validation plan; review entry and exit criteria and action logs.

## Related skills
- `requirements-engineering` - elicitation, writing and managing requirements.
- `architecture-engineering` - architecture evaluation and documentation.
- `engineering-decisions` - recording trade-offs and decisions.
- `safety-critical-engineering` - hazard analysis and safety integrity.
- `human-factors-engineering` - human-system integration and usability validation.
- `testing-engineering` - test design and execution.
- `project-program-management` - schedule, cost and governance.

## Reference files
- [Systems engineering artefacts and worked examples](references/se-artifacts-and-examples.md) - requirement flow-down example, weighted trade study with sensitivity, mass budget with contingency and margin, reliability allocation, V&V planning and technical review entry and exit criteria.

## Agent conduct and safety
- Never present an AI-generated design or calculation as approved professional engineering work.
- Do not change physical systems, production controls, protection settings or safety limits without authorization and qualified review.
- State assumptions, units, tolerances, boundary conditions, standards editions and model limitations.
- Distinguish analysis, simulation, verification, validation and certification.
- Escalate hazards, uncertainty and non-conformance to accountable domain specialists.

## Completion checklist
- [ ] Mission, ConOps, boundary and life-cycle stages are defined.
- [ ] Requirements trace both ways and each has a verification method and success criteria.
- [ ] Architecture alternatives and trade studies are documented with sensitivity.
- [ ] Interfaces have owners, controlled documents and verification status.
- [ ] Budgets, margins and risks are tracked with escalation triggers.
- [ ] Integration, verification and validation plans exist and reviews have entry and exit criteria.
- [ ] Decisions needing accountable authority approval are listed.
