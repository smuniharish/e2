---
name: mechanical-engineering
description: Analyse and design mechanical parts, structures and mechanisms - load cases, stress and strain, factors of safety, beam and thermal stress hand calculations, fatigue with mean-stress correction, buckling and vibration checks, material selection, tolerancing and GD&T concepts, worst-case and statistical tolerance stack-ups, FEA verification and validation, and test correlation - with escalation to qualified engineers. Use when sizing or reviewing a part or assembly, choosing a material, setting tolerances or fits, running or reviewing a stack-up or simulation, or investigating a mechanical failure.
---

# Mechanical Engineering

## Purpose
Make mechanical designs that carry their loads for their full life, fit together at every tolerance extreme, can be made and inspected, and fail safely if they fail. The skill equips an agent to set up load cases, run and check hand calculations, choose between worst-case and statistical tolerancing, judge simulation credibility and report margins with their assumptions. It produces analysis for review; it never approves or certifies a design.

## When to use
- Sizing shafts, brackets, beams, fasteners, enclosures, housings or mechanisms against static and cyclic loads.
- Selecting materials and processes for strength, stiffness, fatigue, corrosion, temperature and cost.
- Defining tolerances, fits and datum schemes; running tolerance stack-ups.
- Planning, reviewing or correlating FEA, thermal or modal analyses.
- Investigating cracks, deformation, wear, loosening or vibration problems.
- Intended users: mechanical, design and test engineers, reviewers, and agents assisting them.

## Scope and non-goals
- Covers solid mechanics, fatigue, thermal effects, tolerancing, material selection, mechanism basics and simulation credibility.
- Production process selection and process capability belong to `manufacturing-engineering`; control loops and actuation to `robotics-control-engineering`.
- Hazard analysis for machinery safety functions belongs to `safety-critical-engineering`; numerical solver accuracy to `numerical-methods`.
- Pressure vessels, lifting equipment, structures for occupancy and other code-governed items need the applicable code and a qualified, often licensed, engineer; this skill only prepares supporting analysis.

## Required inputs and context
- Functional requirements, interfaces, envelope, mass target, design life (hours or cycles), and duty cycle.
- Load cases: magnitudes, directions, points of application, dynamic factors, misuse and transport loads, temperature range.
- Material candidates with minimum (not typical) properties for the specified condition and temperature.
- Applicable codes, customer specifications and required factors of safety; who approves.
- Drawings, CAD, existing test data, failure history, manufacturing process and inspection capability.

## Key concepts
- **Stress and strain**: normal stress sigma = F/A; bending stress sigma = M c / I; shear in torsion tau = T r / J; Hooke's law sigma = E epsilon within the elastic range.
- **Combined stress**: for ductile materials compare an equivalent stress (von Mises) with yield; for brittle materials use maximum normal stress with appropriate criteria.
- **Factor of safety (FoS)**: strength divided by applied stress (or load capacity divided by load). Required values come from codes, specifications and the consequence of failure, not from habit.
- **Margin of safety**: FoS minus 1 in some industries; state which convention is used.
- **Stress concentration**: holes, fillets and notches raise local stress by Kt; critical for fatigue and brittle materials, less for static ductile yield.
- **Fatigue**: cyclic stress below yield can crack parts. Endurance or fatigue strength is reduced by surface finish, size, loading type, temperature and reliability factors; mean stress reduces allowable alternating stress (Goodman, Gerber, Soderberg relationships).
- **Buckling**: slender members in compression fail by instability far below yield; Euler critical load P_cr = pi^2 E I / (K L)^2.
- **Thermal effects**: free expansion dL = alpha L dT; fully constrained thermal stress sigma = E alpha dT; mismatched materials generate stress and gaps.
- **Tolerancing**: size, form, orientation, location, profile and runout controls referenced to datums; material condition modifiers allow bonus tolerance. Stack-ups predict assembly variation.
- **Worst case versus statistical (RSS)**: worst case adds tolerances linearly and guarantees fit at all extremes; RSS combines them as a root sum of squares and predicts a distribution, assuming independent, centred, roughly normal processes.
- **Verification versus validation**: verification checks that the model is solved correctly (mesh convergence, hand-calculation agreement); validation checks that the model represents reality (test correlation).

## Workflow
1. **Define requirements and load cases.** List every operating, misuse, transport, assembly and fault load with magnitude, direction, frequency and temperature; assign required FoS per case and its source.
2. **Draw free-body diagrams.** Establish reactions and internal forces for each part; check equilibrium before calculating stress.
3. **Select candidate materials and processes.** Use minimum properties at temperature, corrosion environment, manufacturability, availability and cost; note anisotropy for printed, rolled or composite parts.
4. **Hand-calculate first.** Axial, bending, torsion, contact and buckling estimates; identify the critical section and the governing failure mode.
5. **Check fatigue for cyclic loads.** Determine alternating and mean stresses at the critical feature, apply stress concentration and endurance modifiers, and compute the fatigue FoS with a mean-stress criterion; also confirm first-cycle yield.
6. **Check thermal and vibration effects.** Expansion mismatch, thermal stress, first natural frequency versus excitation, and fastener loosening risk.
7. **Set tolerances and datums.** Choose a datum scheme matching function and assembly; apply GD&T or plus/minus tolerances consistent with process capability.
8. **Run tolerance stack-ups.** Worst case for safety-critical fits or low volumes; RSS or Monte Carlo for high volumes with capable processes; state assumptions.
9. **Model with FEA where needed.** Boundary conditions representing real constraints, mesh convergence at the critical region, material model appropriate to the stress level, and agreement with hand calculations within an explained difference.
10. **Prototype and test.** Strain gauges, deflection, modal and fatigue tests on critical features; correlate with predictions and update models.
11. **Document.** Calculation package, drawings with tolerances and inspection notes, material and process specifications, test reports and the list of items requiring qualified approval.

## Decision guidance
| Question | Guidance |
|---|---|
| Hand calculation or FEA? | Hand calculation for simple geometry and to bound FEA; FEA for complex geometry, contact or load paths, always checked against a hand estimate |
| Worst case or RSS stack? | Worst case when failure is unacceptable, volume is low or processes are unproven; RSS or Monte Carlo when volume is high, processes are capable and centred, and a small rejected fraction is acceptable |
| Which failure criterion? | Ductile static: von Mises against yield; brittle: maximum normal stress; cyclic: fatigue with mean-stress correction plus first-cycle yield |
| Which mean-stress relationship? | Goodman is conservative and common for design; Gerber fits ductile test data better; Soderberg is most conservative |
| Steel or aluminium? | Stiffness per mass is similar; aluminium is lighter and corrosion tolerant but has no true endurance limit; steel suits high-cycle fatigue and wear |
| Printed or moulded polymer? | Consider creep, temperature, anisotropy and humidity; static strength alone is misleading |

- Factors of safety compensate for uncertainty in loads, material, analysis and manufacturing; larger uncertainty or consequence needs a larger factor or better data.
- If the governing case is buckling or fatigue, increasing yield strength alone does not help; change geometry, stiffness or stress concentration.
- Do not tighten every tolerance; tighten only those in the critical stack and loosen the rest to reduce cost.

## Core practices
- **Must:** Identify hazards, estimate and evaluate risk, then reduce it in order: inherently safe design, safeguards, then information for use.
- **Must:** Separate verification (solving the equations right) from validation (solving the right equations), and quantify uncertainty against experimental data.
- **Must:** Define parts with datum-referenced geometric tolerances that express functional intent, and state the interpretation rules and edition that govern the drawing.
- **Should:** Size parts from first-principles stress analysis - equilibrium, compatibility and material response - and check fatigue, buckling and stress concentration rather than static strength alone.
- **Should:** Work from stakeholder needs through requirements, architecture, integration, verification and validation, with technical reviews and trade studies at each gate.

## Implementation patterns
Core formulas (worked numbers in the reference file):
- Axial: sigma = F / A. Bending: sigma = M c / I with I = b h^3 / 12 for a rectangle. Cantilever tip deflection: delta = F L^3 / (3 E I).
- Constrained thermal stress: sigma = E alpha dT.
- Modified Goodman fatigue FoS: 1 / n = sigma_a / S_e + sigma_m / S_ut; first-cycle yield FoS = S_y / (sigma_a + sigma_m).
- Corrected endurance limit: S_e = k_a k_b k_c k_d k_e S_e_prime, with S_e_prime about 0.5 S_ut for steels below about 1400 MPa ultimate strength.
- Worst-case stack: T_wc = sum of |tolerances|. RSS stack: T_rss = sqrt(sum of tolerances squared).

Monte Carlo stack check (standard Python):
```python
import random
random.seed(1)
def gap():
    housing = random.gauss(48.00, 0.10 / 3)
    return housing - sum(random.gauss(15.90, 0.05 / 3) for _ in range(3))
n = 200_000
low = sum(gap() < 0.10 for _ in range(n)) / n
print(f"fraction below 0.10 mm: {low:.1e}")
```
The analytic normal result is about 2.9e-6; 200 000 samples observe only zero to a few such events, so rare-tail estimates need far more samples or the analytic calculation.

## Verification and acceptance
- Every load case traces to a requirement or scenario and has a calculated FoS that meets the required value, with the source of that value stated.
- Hand calculation and FEA agree within an explained difference at the critical location; mesh convergence shown (peak stress change under a stated percentage between refinements).
- Fatigue assessment includes stress concentration, surface and size factors, mean stress and required life.
- Tolerance stack-ups exist for every functional fit, with method, assumptions and predicted minimum and maximum (or distribution).
- Material certificates and process specifications match analysis assumptions.
- Prototype test results correlate with predictions; discrepancies explained and models updated.
- Drawings are reviewed for datum scheme, completeness, inspectability and process capability.

## Common failure modes
- **Wrong boundary conditions** -> FEA fixed supports make parts look stiffer and stresses shift -> model real stiffness of supports and contacts; bound with alternative constraints.
- **Stress singularities mistaken for real peaks** -> stress grows with mesh refinement at sharp corners -> model actual fillets or evaluate away from the singularity.
- **Fatigue ignored** -> cracks at holes, welds or fillets after cycling -> perform fatigue checks with Kt and mean stress.
- **Buckling missed** -> slender struts collapse below yield -> check Euler and local buckling.
- **Typical material properties used** -> real parts weaker -> use minimum specified properties at temperature.
- **Tolerance stack unchecked** -> interference or excessive gap in assembly -> run stacks for all functional fits.
- **RSS used with uncentred or non-capable processes** -> more rejects than predicted -> verify capability and centring, or use worst case or shifted-mean Monte Carlo.
- **Thermal mismatch ignored** -> joints loosen or crack over temperature cycles -> compute differential expansion and design compliance.

## Troubleshooting
- Fracture surface with beach marks and ratchet marks suggests fatigue; route a formal investigation to `root-cause-analysis` and a materials specialist.
- Unexpected deflection: check actual section, material, load path and support stiffness before blaming the model.
- Fastener loosening: check preload, joint stiffness, vibration and embedding; consider locking methods validated for the application.

## Escalation and limitations
- Code-governed equipment (pressure, lifting, structural, medical, aerospace, vehicles) requires a qualified, often licensed, engineer and the applicable code.
- Stop and escalate when a FoS is below the required value, when load cases are uncertain, when failure could injure people, or when test results contradict analysis.
- If a released or fielded part is found below the required FoS, or a qualification test fails: stop further release, quarantine affected stock, raise a non-conformance with the evidence, and let the responsible qualified engineer decide on use-as-is, rework, field action or recall. Physical parts cannot be rolled back like software, so treat shipped hardware decisions as irreversible.
- This skill cannot certify, sign or stamp designs, or approve release.

## Expected output
Requirements and load-case table; free-body diagrams; hand calculations with FoS per case; fatigue, buckling, thermal and vibration checks; material and process rationale; tolerance and datum scheme; stack-up results; FEA verification and validation summary; test correlation; open items for qualified approval.

## Related skills
- `manufacturing-engineering` - process selection, capability and inspection.
- `numerical-methods` - solver accuracy and convergence for simulation.
- `robotics-control-engineering` - mechanisms with actuation and control.
- `safety-critical-engineering` - hazard analysis and safety functions.
- `reliability-engineering` - life testing and wear-out statistics.
- `root-cause-analysis` - structured failure investigation.

## Reference files
- [Stress, fatigue and tolerance worked examples](references/stress-fatigue-tolerance-examples.md) - axial, bending, thermal and Goodman fatigue calculations, worst-case versus RSS versus Monte Carlo stack-up, GD&T concepts and FEA credibility checklist.

## Agent conduct and safety
- Never present an AI-generated design or calculation as approved professional engineering work.
- Do not change physical systems, production controls, protection settings or safety limits without authorization and qualified review.
- State assumptions, units, tolerances, boundary conditions, standards editions and model limitations.
- Distinguish analysis, simulation, verification, validation and certification.
- Escalate hazards, uncertainty and non-conformance to accountable domain specialists.

## Completion checklist
- [ ] Load cases, design life and required factors of safety are stated with their sources.
- [ ] Hand calculations identify the critical section and governing failure mode.
- [ ] Fatigue, buckling, thermal and vibration checks are done or explicitly not applicable.
- [ ] Tolerance stack-ups document method and assumptions for every functional fit.
- [ ] Simulation is verified (convergence, hand check) and validated or marked unvalidated.
- [ ] Calculations and tests actually performed are distinguished from those planned.
- [ ] Items needing qualified or licensed approval are listed.
