# Systems Engineering Artefacts and Worked Examples

Numbers were recomputed with a script. All data are illustrative.

## 1. Requirement flow-down example

Stakeholder need (STK-OPS-004): "Operators need the instrument to collect science data during every daylight pass for five years."

| Level | ID | Requirement | Verification |
|---|---|---|---|
| System | SYS-PWR-012 | The system shall supply at least 180 W continuous to the instrument bus at end of life. | Analysis + Test |
| Subsystem | EPS-012 | The solar array shall generate at least 260 W at end of life at worst-case sun angle. | Analysis (degradation model) |
| Subsystem | EPS-013 | The battery shall support 180 W for the longest eclipse with depth of discharge not exceeding 30 %. | Test + Analysis |
| Interface | ICD-EPS-INS-01 | The instrument bus voltage shall be 28 V +/- 4 V at the instrument connector. | Test |

Checks:
- Every child traces to a parent; the parent is fully covered by its children (coverage analysis, not just links).
- Derived requirements (for example depth-of-discharge limits) record their rationale.
- Each requirement is singular, measurable and implementation-free at its level.

Requirement wording checks: one "shall" per requirement; no vague terms (adequate, user-friendly, as appropriate, minimise) without a measure; no "and/or"; no TBD without an owner and date to resolve it.

## 2. Weighted trade study with sensitivity

Criteria and weights agreed before scoring: performance 0.35, cost 0.25, risk 0.25 (higher score = lower risk), mass 0.15 (higher score = lower mass). Scores 1 to 10 with written rationale.

| Option | Performance | Cost | Risk | Mass | Weighted total |
|---|---|---|---|---|---|
| A | 8 | 5 | 7 | 6 | 6.70 |
| B | 6 | 8 | 8 | 7 | 7.15 |
| C | 9 | 4 | 4 | 5 | 5.90 |

Option B leads with the baseline weights.

Sensitivity on the weight given to performance (mass weight fixed at 0.15):

| Weights (perf / cost / risk / mass) | A | B | C | Leader |
|---|---|---|---|---|
| 0.35 / 0.25 / 0.25 / 0.15 | 6.70 | 7.15 | 5.90 | B |
| 0.45 / 0.20 / 0.20 / 0.15 | 6.90 | 6.95 | 6.40 | B (narrow) |
| 0.50 / 0.15 / 0.20 / 0.15 | 7.05 | 6.85 | 6.65 | A |

Interpretation:
- The decision flips between B and A when performance weight rises to about half the total. The ranking is sensitive; report this rather than presenting B as a clear winner.
- Ask stakeholders whether performance truly deserves that much weight; check whether any option fails a mandatory threshold (thresholds are screens, not weighted criteria).
- Scores are ordinal judgements; small differences (under about 0.3 here) are not meaningful without uncertainty analysis.
- Record the decision, the reason, the dissent and the conditions that would reopen it.

## 3. Mass budget with contingency and margin

Contingency reflects design maturity (higher for new designs, lower for flight-proven items). Maximum expected value (MEV) = current best estimate (CBE) x (1 + contingency).

| Element | CBE (kg) | Maturity | Contingency | MEV (kg) |
|---|---|---|---|---|
| Structure | 42.0 | Modified existing | 5 % | 44.10 |
| Power | 18.5 | New design, analysed | 15 % | 21.28 |
| Payload | 27.3 | Concept | 30 % | 35.49 |
| Harness | 12.2 | Estimated | 10 % | 13.42 |
| Total | 100.0 | | | 114.29 |

- Allocation (not-to-exceed) 120 kg: margin = 120 - 114.29 = 5.71 kg, which is 4.76 % of the allocation.
- Policy check: if the programme requires at least 10 % margin at this phase, this is a breach to escalate even though the total looks under the limit.
- Track CBE, MEV and margin over time as a TPM chart; investigate trends, not only the latest value.
- Contingency percentages are organisational policy; use the programme's table.

## 4. Reliability allocation

System of three elements in series, system reliability requirement 0.95 for the mission.
- Equal allocation: each element needs R = 0.95^(1/3) = 0.9830.
- Weighted allocation by complexity or state of the art is usually more realistic: give a mature element a higher target and a novel one a lower target, then check the product meets 0.95.
- For a constant failure rate, R = exp(-lambda t); allocation can be done on failure rates that sum to the system rate.
- Hand detailed reliability modelling to `reliability-engineering`.

## 5. Interface control document contents

1. Scope, parties, owners and change authority.
2. Interface diagram and list of interface items.
3. Physical and mechanical: envelopes, mounting, mass properties, tolerances, datums.
4. Electrical: connectors and pinouts, voltages and tolerances, currents, grounding and bonding, protection, EMC requirements.
5. Data and software: protocols, message formats, units, timing, rates, error handling, versions.
6. Thermal and environmental: heat flows, temperatures, vibration and shock at the interface.
7. Human and operational interactions where relevant.
8. Verification of each interface requirement and responsibility for each side.
9. Open issues with owners and due dates; revision history.

## 6. Verification and validation planning

Methods:
- **Inspection**: visual or measurement checks of physical attributes and documents (labels, dimensions, workmanship).
- **Analysis**: models, calculations and simulation; requires validated models and stated uncertainty.
- **Demonstration**: operating the system to show a function without detailed instrumentation.
- **Test**: controlled stimulus with instrumented measurement against quantitative criteria.

Verification matrix example:

| Req | Method | Level | Success criteria | Facility | Status |
|---|---|---|---|---|---|
| SYS-PWR-012 | A, T | System | at least 180 W at EOL (analysis); 205 W at BOL (test) | Power lab, model v3 | Open |
| ICD-EPS-INS-01 | T | Interface | 24 to 32 V under all load steps | Integration rig | Planned |

Validation: run ConOps scenarios with representative operators, environments and data; capture whether stakeholder needs are met, including unplanned operator workarounds.

## 7. Technical reviews: entry and exit criteria

| Review | Purpose | Typical entry criteria | Typical exit criteria |
|---|---|---|---|
| Mission or concept review | Need and concept are sound | ConOps draft, stakeholder needs, initial risk | Agreed objectives and feasible concept |
| Requirements review | Requirements are complete and verifiable | Baseline-candidate requirements with rationale and methods | Approved functional baseline; TBDs owned |
| Preliminary design review | Design approach meets requirements with acceptable risk | Architecture, allocations, interfaces, budgets, trade studies, preliminary analyses | Allocated baseline; risks and margins accepted |
| Critical design review | Detailed design is ready to build | Detailed designs, analyses, ICDs, verification plans, producibility evidence | Product baseline release for build; actions owned |
| Test readiness review | Ready to start formal tests | Procedures approved, articles configured, facilities calibrated, safety reviewed | Authorisation to test |
| Operational or acceptance readiness | Ready to operate or deliver | Verification complete, validation results, operations and support ready | Authorisation to transition |

Rules:
- Publish criteria before the review and assess evidence against them.
- Record findings, action owners and dates; close actions with evidence.
- If entry criteria are not met, postpone or hold a delta review; do not lower criteria silently.

Freshness: review names, contingency tables and life-cycle models vary by organisation and edition of governing standards; confirm the programme's tailoring; last reviewed 2026-12.
