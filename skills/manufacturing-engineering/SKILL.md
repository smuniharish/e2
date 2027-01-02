---
name: manufacturing-engineering
description: Industrialise products and run capable production processes - process selection, design for manufacture and assembly, process flow and takt, process FMEA, control plans, measurement system checks, process capability (Cp, Cpk, Pp, Ppk) with confidence, first-article inspection, pilot builds, yield and OEE, supplier and change control - with escalation to qualified engineers. Use when moving a design into production, choosing a manufacturing process, reviewing manufacturability, building a PFMEA or control plan, judging process capability, qualifying a supplier or line, or investigating yield loss and escapes.
---

# Manufacturing Engineering

## Purpose
Make a product repeatably, safely and economically at the required rate and quality. The skill guides an agent through choosing processes, designing the flow, analysing process risk, proving capability with valid data, controlling the process in production and managing change, with honest evidence at each step instead of claims that a prototype success proves production readiness.

## When to use
- New product introduction, scale-up, line transfer or second-source qualification.
- Selecting a process (machining, moulding, casting, sheet metal, additive, PCB assembly, welding, adhesive joining).
- DFM/DFA reviews, process flow and takt design, fixture and poka-yoke design.
- Building or reviewing a process FMEA and control plan; planning first-article inspection.
- Judging Cp/Cpk or deciding whether a process is ready for release.
- Investigating scrap, rework, low first-pass yield, escapes or customer complaints.

## Scope and non-goals
- Covers process design, industrialisation, process risk, capability, inspection, production control and change management.
- Product design calculations belong to `mechanical-engineering`, `electrical-engineering` and `hardware-engineering`; statistical depth of SPC and MSA to `quality-process-improvement` and `statistical-analysis`.
- Capacity scheduling belongs to `production-planning`; suppliers' commercial terms to `procurement`; formal investigations to `root-cause-analysis`.
- Machinery safety integrity belongs to `safety-critical-engineering`.
- Out of scope: releasing product, signing off customer approvals or changing live production parameters without authorisation.

## Required inputs and context
- Released or near-release design data: drawings, models, BOM, critical and special characteristics, tolerances.
- Volume forecast, ramp profile, target cost, quality targets (for example ppm, first-pass yield) and customer-specific requirements.
- Available equipment, tooling, floor space, labour skills, shifts and available time.
- Existing PFMEA, control plans, capability data, measurement system data, supplier records and lessons learned.
- Regulatory and customer approval requirements for production part approval or first-article inspection.

## Key concepts
- **DFM/DFA**: design choices that reduce part count, operations, orientations and special tooling; tolerances matched to process capability.
- **Takt time**: available production time divided by customer demand; cycle time per station must be at or below takt.
- **Process flow and bottleneck**: the slowest constrained step sets throughput; balance work or add capacity there first.
- **PFMEA**: per process step, list failure modes, effects, causes, prevention and detection controls; rate severity, occurrence and detection; prioritise actions by severity first. Action-priority tables prioritise better than the product of ratings (RPN), which hides high-severity items.
- **Control plan**: for each process step and characteristic - specification, measurement method, sample size and frequency, control method and reaction plan.
- **Special characteristics**: product or process characteristics affecting safety, regulation, fit or function; they need tighter control and traceability.
- **Measurement system analysis (MSA)**: confirm resolution, bias, linearity, stability, repeatability and reproducibility before trusting data.
- **Capability indices**: Cp = (USL - LSL) / 6 sigma_within (potential); Cpk = min(USL - mean, mean - LSL) / 3 sigma_within (actual, accounts for centring); Pp and Ppk use overall standard deviation (performance). Valid only for stable, in-control processes and approximately normal data or a suitable transformation.
- **First-article inspection (FAI)**: full documented verification of every design characteristic on a first production part made with production tooling, processes and materials; repeated after relevant changes.
- **OEE**: availability x performance x quality. **Rolled throughput yield**: product of first-pass yields of each step.

## Workflow
1. **Confirm requirements.** Volume, ramp, cost target, quality targets, special characteristics and customer approval requirements.
2. **Select processes.** Compare candidates on geometry, material, tolerance capability, volume economics, tooling lead time and cost, and environmental impact.
3. **Run DFM/DFA.** Review parts and assembly with design; record changes accepted and risks accepted.
4. **Design the flow.** Process flow diagram, takt, station cycle times, line balance, material flow, fixtures, error-proofing and operator ergonomics.
5. **Build the PFMEA.** Per step, failure modes, effects, causes, controls and ratings; act on high-severity items first regardless of RPN.
6. **Write the control plan.** Derive from PFMEA and special characteristics; define reaction plans that contain suspect product.
7. **Validate measurement systems.** Gauge R&R and bias checks on every gauge measuring a special or critical characteristic.
8. **Run pilot builds and FAI.** Production tooling, materials, operators and rate; full characteristic inspection with traceable records.
9. **Prove capability.** Confirm statistical control with control charts, then compute Cp/Cpk (and Pp/Ppk) with enough data (often 100+ values) and confidence bounds; compare with targets.
10. **Release and monitor.** SPC on key characteristics, yield and scrap tracking, OEE, escapes and field returns; feed back to PFMEA.
11. **Control change.** Any change in design, material, supplier, process, location or equipment triggers impact assessment, revalidation as needed and customer notification where required.
12. **Improve continuously.** Pareto losses, run corrective action with verified root cause, and update standards and lessons learned.

## Decision guidance
| Decision | Guidance |
|---|---|
| Machining vs moulding vs casting | Low volume or tight tolerance: machining; high volume polymer parts: injection moulding (tool cost amortised); complex metal shapes at medium-high volume: casting plus finish machining |
| Additive manufacturing | Low volume, complex geometry, fixtures and prototypes; check anisotropy, porosity, surface finish and qualification needs |
| Inspection vs prevention | Prefer error-proofing and process control; 100 % visual inspection typically misses a meaningful share of defects |
| Capability acceptance | Common targets: Cpk at least 1.33 for ongoing processes, higher (for example 1.67) for initial studies or special characteristics; use the customer's requirement when specified |
| Cpk below target | Centre the process if Cp is adequate; reduce variation if Cp is low; contain with 100 % inspection or sorting only temporarily |
| Sample size for capability | Prefer more than about 50 independent values (often 100 or more); report a lower confidence bound, not just the point estimate |

- Capability means nothing if the process is not in statistical control or the gauge cannot discriminate.
- A process can be capable and still produce defects from special causes; keep SPC and reaction plans.
- Severity cannot be reduced by better detection; only design or process change reduces severity.

## Core practices
- **Must:** Run work as a managed process: plan it, do it, check it against objectives, and act on the results to improve.
- **Must:** Identify hazards, estimate and evaluate risk, then reduce it in order: inherently safe design, safeguards, then information for use.
- **Should:** Establish statistical control and a capable measurement system before computing capability indices, and report capability with sample size and confidence bounds.
- **Should:** Work from stakeholder needs through requirements, architecture, integration, verification and validation, with technical reviews and trade studies at each gate.

## Implementation patterns
- Takt = available time / demand (27 000 s / 900 units = 30 s).
- Capability: Cp = (USL - LSL) / (6 s), Cpk = min((USL - xbar) / (3 s), (xbar - LSL) / (3 s)).
- Approximate one-sided lower confidence bound for Cpk: Cpk_hat - z x sqrt(1 / (9 n) + Cpk_hat^2 / (2 (n - 1))).
- OEE = availability x performance x quality; RTY = product of step first-pass yields.

Capability calculator (standard Python):
```python
from statistics import NormalDist, mean, stdev
import math
def capability(values, lsl, usl, conf=0.95):
    xbar, s, n = mean(values), stdev(values), len(values)
    cp = (usl - lsl) / (6 * s)
    cpk = min(usl - xbar, xbar - lsl) / (3 * s)
    z = NormalDist().inv_cdf(conf)
    lower = cpk - z * math.sqrt(1 / (9 * n) + cpk**2 / (2 * (n - 1)))
    return cp, cpk, lower
```
Note: stdev of all values gives overall sigma (Pp/Ppk style); for within-subgroup sigma use the subgroup range or pooled standard deviation.

## Verification and acceptance
- DFM/DFA review records with design responses.
- Process flow, takt and line-balance evidence that each station meets takt with margin.
- PFMEA covering every process step; all high-severity items have actions or documented acceptance by the right authority.
- Control plan covering every special characteristic with method, frequency and reaction plan.
- MSA results acceptable for each gauge used on special characteristics.
- FAI report covering every drawing characteristic with measured values and traceability to materials and tooling.
- Capability study showing control charts in control, data distribution check, n, Cp/Cpk and lower confidence bound meeting target.
- Pilot build yield, scrap and defect Pareto with actions.
- Change control and supplier notification procedure in place.

## Common failure modes
- **Prototype success treated as production readiness** -> ramp failures -> run pilot builds at rate with production tooling and operators.
- **Capability computed on unstable process** -> misleading Cpk -> chart first; remove special causes.
- **Gauge variation dominates** -> good parts rejected and bad accepted -> MSA before capability.
- **RPN ranking hides severe failures** -> high-severity items not addressed -> prioritise by severity and action-priority logic.
- **Inspection instead of control** -> escapes continue -> error-proof and control the cause.
- **Uncontrolled change** -> new defect modes -> change control with revalidation.
- **Small-sample Cpk** -> overconfidence -> report confidence bounds and collect more data.
- **Ignoring operator ergonomics and safety** -> injuries and variation -> include task design and safeguarding.

## Troubleshooting
- Yield drop: stratify defects by line, shift, operator, material lot, tool and time; check recent changes first.
- Shifted mean: check tool wear, offsets, material lot, fixture wear and temperature.
- Increased spread: check gauge, fixture clamping, machine condition and incoming material variation.
- Intermittent escapes: check reaction plans, containment boundaries and whether detection operates as designed.
- Suspect product or a failed change: quarantine all product made since the last good check (work in progress, stock and in-transit), use lot traceability to bound the population, and have the quality authority decide customer notification and recall; reverting to the last validated process settings is itself a change that needs approval and verification, and product already shipped cannot be recovered by reverting the process.

## Escalation and limitations
- Product safety, regulated products and special characteristics need qualified engineering and quality approval.
- Stop and escalate when a safety or regulatory characteristic is not capable, when suspect product may have shipped, or when a change lacks approval.
- This skill cannot approve production part submissions, certify products or authorise production changes.

## Expected output
Manufacturing readiness assessment; process selection rationale; DFM/DFA findings; process flow and takt analysis; PFMEA; control plan; MSA and capability studies with confidence; FAI report; pilot build report; change and supplier control plan; improvement actions.

## Related skills
- `quality-process-improvement` - SPC, MSA and DMAIC depth.
- `mechanical-engineering` - tolerances and stack-ups that set process requirements.
- `hardware-engineering` - electronics assembly and test coverage.
- `production-planning` - capacity and scheduling.
- `root-cause-analysis` - verified causes for defects and escapes.
- `supply-chain-management` - supplier capability and continuity.
- `sustainability-engineering` - process energy, scrap and material impacts.

## Reference files
- [Capability, PFMEA and FAI](references/capability-pfmea-fai.md) - worked Cp/Cpk/Ppk numbers with confidence bounds and ppm, takt/OEE/RTY examples, PFMEA and control-plan templates, first-article inspection procedure and process selection table.
- [Design for additive manufacturing](references/design-for-additive-manufacturing.md) - process comparison, test coupons, holes, fasteners and inserts, orientation rules, mesh checks and safe handover to the printer.

## Agent conduct and safety
- Never present an AI-generated design or calculation as approved professional engineering work.
- Do not change physical systems, production controls, protection settings or safety limits without authorization and qualified review.
- State assumptions, units, tolerances, boundary conditions, standards editions and model limitations.
- Distinguish analysis, simulation, verification, validation and certification.
- Escalate hazards, uncertainty and non-conformance to accountable domain specialists.

## Completion checklist
- [ ] Volume, takt, quality targets and special characteristics are stated.
- [ ] Process selection and DFM/DFA decisions are recorded with rationale.
- [ ] PFMEA and control plan cover every step and special characteristic.
- [ ] MSA precedes capability; capability is reported with n and confidence bounds.
- [ ] FAI and pilot build evidence exist or are clearly marked as planned.
- [ ] Change control and reaction plans are defined.
- [ ] Items requiring qualified or customer approval are listed.
