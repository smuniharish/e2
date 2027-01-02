---
name: electrical-engineering
description: Analyse, design and review electrical and power systems - circuit analysis, load and power budgets, conductor sizing and voltage drop, fault levels and protection coordination, component derating, grounding and bonding, insulation coordination, EMC and power quality (harmonics, unbalance, transients) - with explicit assumptions and escalation to qualified engineers. Use when sizing supplies, cables or protection, reviewing a power architecture or panel, diagnosing nuisance trips, overheating, noise or harmonic problems, or preparing electrical evidence for review and certification.
---

# Electrical Engineering

## Purpose
Turn electrical requirements into a design basis that is calculated, protected, grounded and testable: every load has a source with margin, every conductor and device is rated for its worst credible condition, every fault is cleared by the intended device, and every claim is backed by a calculation or measurement. This skill produces analysis and review evidence for qualified engineers; it never certifies an installation or product.

## When to use
- Building a power budget for a product, panel, rack or site; sizing converters, transformers, UPS or batteries.
- Sizing cables and busbars for current, voltage drop and fault withstand; checking breaker or fuse breaking capacity.
- Reviewing protection coordination, grounding and bonding, isolation, creepage and clearance assumptions.
- Diagnosing nuisance tripping, overheating, flicker, harmonic distortion, ground loops or EMC failures.
- Preparing calculation packages, single-line diagrams and test plans for review, inspection or certification.
- Intended users: electrical and electronics engineers, test engineers, technical reviewers and agents supporting them.

## Scope and non-goals
- Covers lumped-circuit analysis, AC and DC power distribution, protection, grounding, derating, EMC and power quality at system level.
- Board-level schematic, PCB, decoupling and bring-up belong to `hardware-engineering`; firmware and microcontroller peripherals to `embedded-systems`; motor control loops to `robotics-control-engineering`.
- Functional-safety integrity (SIL/ASIL) analysis belongs to `safety-critical-engineering`; numerical solver accuracy to `numerical-methods`.
- Out of scope: stamping or sealing designs, issuing compliance declarations, setting live protection relays, or authorising work on energised equipment.

## Required inputs and context
- Supply characteristics: nominal voltage and tolerance, frequency, phases, earthing arrangement, available fault level or source impedance.
- Load list with steady-state, peak, inrush and duty cycle per load; diversity assumptions and growth allowance.
- Environment: ambient temperature range, altitude, enclosure, installation method, pollution degree, humidity, vibration.
- Applicable installation codes and product standards for the jurisdiction and market (edition and year), and who the authority having jurisdiction is.
- Existing single-line diagrams, schematics, datasheets, protection settings, test records and incident history.
- Mark each input as known, assumed or unknown; an assumed fault level or ambient temperature must be flagged for confirmation.

## Key concepts
- **Ohm's and Kirchhoff's laws**: V = I R; currents into a node sum to zero; voltages around a loop sum to zero. Nodal and mesh analysis follow directly; superposition applies only to linear circuits.
- **Power**: DC P = V I; single-phase AC P = V I cos(phi); balanced three-phase P = sqrt(3) V_L I_L cos(phi). Apparent power S (VA) sizes conductors and sources; real power P (W) sizes energy and heat.
- **RMS and crest factor**: heating follows RMS current; non-sinusoidal loads have RMS higher than the fundamental and crest factors above 1.414.
- **Conductor resistance** rises with temperature (copper about 0.393 %/K near room temperature); size for the hot conductor, not the 20 degC datasheet value.
- **Prospective fault current**: available short-circuit current at a point, limited by source and cable impedance. Protective devices must interrupt it (breaking capacity) and conductors must withstand the let-through energy (I squared t) until clearance.
- **Coordination (selectivity)**: the device nearest the fault clears first; upstream devices stay closed. Check time-current curves across the full range, including instantaneous regions.
- **Grounding and bonding**: protective earthing provides a low-impedance fault path so protection operates and touch voltage stays safe; functional and signal references are separate concerns. Bonding equalises potential between exposed conductive parts.
- **Insulation coordination**: clearance (through air) is driven by impulse withstand and altitude; creepage (along surfaces) by working voltage, pollution degree and material group.
- **Derating**: operating a part below its rated stress (voltage, current, power, temperature) to gain margin and life.
- **EMC**: emissions and immunity. Coupling paths are conducted, capacitive, inductive and radiated; loop area, return paths and edge rates dominate.
- **Power quality**: harmonics (THD), voltage unbalance, sags, swells, transients, flicker and frequency deviation.

## Workflow
1. **Define the electrical envelope.** Record supply ranges, earthing system, available fault level, environment and applicable codes with editions; name the reviewing authority.
2. **Build the load list and power budget.** Per load: steady, peak, inrush, duty and efficiency of each conversion stage; apply diversity only with a documented basis and add explicit growth margin.
3. **Draw the architecture.** Single-line diagram or power tree showing sources, conversion stages, distribution, protection devices, isolation points and earthing.
4. **Size conductors and conversion.** Size for RMS current with installation and temperature correction factors, then check voltage drop at worst-case load and hot conductor resistance.
5. **Calculate fault levels.** Estimate prospective short-circuit current at each bus from source impedance and cable impedance; confirm breaking capacity and conductor withstand.
6. **Select and coordinate protection.** Choose fuses, breakers, RCDs and electronic protection; overlay time-current curves to show selectivity, and verify the minimum fault (end of longest cable) still trips within required disconnection time.
7. **Design grounding, bonding and isolation.** Define protective earth paths, bonding points, signal references, isolation barriers, creepage and clearance against working and impulse voltages.
8. **Apply derating and thermal checks.** Derate components for voltage, current, power and temperature; estimate losses and temperature rise in enclosures and on busbars.
9. **Assess EMC and power quality.** Identify noisy sources (switching converters, drives) and victims; plan filtering, layout and cable segregation; estimate harmonic currents and neutral loading for non-linear loads.
10. **Record hazards and safety measures.** Shock, arc flash, stored energy (capacitors, batteries), fire and isolation; specify interlocks, discharge paths, labelling and lockout/tagout points; route integrity analysis to `safety-critical-engineering`.
11. **Plan verification.** Calculations independently checked; insulation resistance, earth continuity, dielectric withstand, functional, overload, fault and EMC tests with pass criteria and qualified test personnel.
12. **Document and hand off.** Calculation package, single-line diagram, protection settings table, derating register, test plan and the list of items needing qualified sign-off.

## Decision guidance
| Situation | Prefer | Because |
|---|---|---|
| Long low-voltage DC run with high current | Larger conductor, higher distribution voltage, or local conversion | Drop and loss scale with I squared R; doubling voltage quarters loss for the same power |
| Load with high inrush (motors, capacitive inputs) | Time-delay fuse or curve matched to inrush, plus soft-start or NTC/active limiting | Avoid nuisance trips without oversizing the protection |
| Selectivity required for continuity | Discriminating devices with verified curve overlap; zone-selective interlocking where justified | Upstream trips take out unrelated loads |
| Many non-linear single-phase loads on three-phase four-wire | Size neutral for triplen harmonics; consider filters or active front ends | Third-harmonic currents add in the neutral |
| Mixed-signal system with noise problems | Single reference strategy, controlled return paths, filtering at the boundary | Ground loops and shared return impedance couple noise |
| Battery or capacitor bank | Fusing at the source, pre-charge, discharge path, interlocked access | Stored energy is available even when isolated |

- Treat nominal ratings as the start: check rating under fault, transient, altitude and temperature conditions.
- Use worst-case (minimum supply, maximum load, hot conductors) for voltage drop; use maximum source and minimum impedance for breaking capacity; use minimum fault for disconnection time. These are different worst cases.
- When code tables and calculations disagree, the applicable code governs; record both and escalate.
- Prefer eliminating a hazard (lower voltage, isolation by design) over relying on procedures.

## Core practices
- **Must:** Derive the required safety integrity from hazard analysis, and apply lifecycle activities and verification depth proportional to that integrity level.
- **Should:** Analyse circuits from first principles (Kirchhoff's laws, node and mesh methods, energy-storage dynamics) and sanity-check every simulation or tool output against a hand estimate.
- **Should:** Apply documented derating to voltage, current, power and temperature for every stressed part, and record the applied stress ratio against the rated limit.
- **Should:** Work from stakeholder needs through requirements, architecture, integration, verification and validation, with technical reviews and trade studies at each gate.

## Implementation patterns
Core formulas (verify units every time; worked numbers are in the reference file):
- Round-trip conductor resistance: R = rho x 2L / A (rho copper about 0.0172 ohm mm2/m at 20 degC; multiply by 1 + 0.00393 x (T - 20) for temperature).
- Voltage drop: V_drop = I x R (DC or resistive); for AC feeders include reactance and power factor.
- Converter input power: P_in = P_out / efficiency; sum per stage and add margin before sizing the upstream source.
- Transformer-limited fault current (infinite source): I_sc = I_fl / z_pu, with I_fl = S / (sqrt(3) V_L).
- Total harmonic distortion: THD = sqrt(sum of I_h squared for h >= 2) / I_1.
- First-order filter corner: f_c = 1 / (2 pi R C).

A minimal, reproducible calculation helper (standard Python, no packages):
```python
import math
def dc_drop(i_a, length_m, area_mm2, temp_c=20.0, rho20=0.0172, alpha=0.00393):
    r = rho20 * 2 * length_m / area_mm2 * (1 + alpha * (temp_c - 20))
    return i_a * r, i_a * i_a * r  # volts dropped, watts lost
v, p = dc_drop(10, 15, 10, temp_c=70)
print(f"drop {v:.3f} V, loss {p:.2f} W")  # drop 0.617 V, loss 6.17 W
```

## Verification and acceptance
- Every load in the budget traces to a datasheet or measurement; total demand plus margin is below source rating at the worst ambient.
- Voltage at the most remote load stays within its input tolerance at minimum supply and maximum load (show the number).
- Each protective device's breaking capacity exceeds the calculated maximum prospective fault current at its location.
- Time-current overlay demonstrates selectivity for the agreed fault range, and minimum fault clears within the required disconnection time.
- Derating register shows stress ratios for all power and safety-relevant parts, with exceptions justified and approved.
- Earth continuity, insulation resistance and dielectric tests are specified with values from the applicable standard (look them up for the edition; do not invent).
- EMC pre-compliance scan plan exists for conducted and radiated emissions and the relevant immunity tests.
- An independent qualified reviewer has checked calculations; this skill cannot substitute for that review.

## Common failure modes
- **Voltage drop ignored on low-voltage DC** -> brownouts and resets at the far end -> calculate with hot resistance and peak current; raise voltage or conductor size.
- **Breaking capacity below fault level** -> device fails violently during a fault -> calculate prospective fault current; use current-limiting devices or higher-rated ones.
- **Nuisance trips on inrush** -> protection curve too fast for capacitor or motor inrush -> match curve or add inrush limiting.
- **No trip on remote faults** -> long cable impedance limits fault current below instantaneous trip -> check minimum fault and adjust device or conductor.
- **Neutral overheating** -> triplen harmonics from non-linear loads -> measure harmonics; oversize neutral or filter.
- **Ground loops and noise** -> multiple return paths with shared impedance -> define one reference strategy and control return currents.
- **Typical values used as limits** -> parts overstressed at tolerance extremes -> use datasheet maximums and derating.
- **Stored energy overlooked** -> shock after isolation -> add discharge resistors, warning labels and verification before work.

## Troubleshooting
- Intermittent resets: log supply voltage at the load with a scope triggered on dips during load steps; compare with the budget's worst case.
- Breaker trips with no apparent overload: capture inrush and RMS with a true-RMS meter or power analyser; check for earth leakage on RCDs.
- Hot terminations: thermal imaging under load, then torque check and contact resistance; never work live without authorisation and qualified personnel.
- EMC failure: identify the frequency, correlate with switching frequency harmonics or clock edges, and use near-field probes to find the source before redesigning.

## Security, reliability and performance
- Protect remote-operable breakers, relays and power-management interfaces as safety-relevant controls; changes need authorisation and audit.
- Reliability follows temperature: every 10 K of avoidable rise matters for capacitors and insulation; design thermal margin first.
- Efficiency is a design requirement: losses become heat, cost and emissions; route energy questions to `sustainability-engineering`.

## Failure recovery
- Failed test, trip or commissioning fault: de-energise, isolate and lock off; do not repeatedly reset a protective device or raise its setting to clear the symptom. Find and correct the cause, then re-test before re-energising.
- Recoverable versus irreversible: wrong settings, loose terminations and nuisance trips are recoverable after correction and re-test; evidence of arcing, overheating or insulation damage means the equipment stays out of service until a qualified person has inspected, repaired or replaced it and insulation and protection tests have passed.

## Escalation and limitations
- Installation design, protection settings, arc-flash studies and compliance declarations require a qualified, and where required licensed, electrical engineer and the authority having jurisdiction.
- Stop and escalate on: work on or near energised equipment, unknown fault levels, missing earthing information, conflicts with code, or any proposal to bypass protection or interlocks.
- This skill cannot certify conformity, approve energisation or replace on-site inspection and testing.

## Expected output
Electrical design basis; load list and power budget; single-line diagram or power tree; conductor, voltage-drop and fault-level calculations; protection selection and coordination evidence; grounding and isolation description; derating register; EMC and power-quality assessment; test plan; open items requiring qualified sign-off.

## Related skills
- `hardware-engineering` - board-level power, decoupling, signal integrity and bring-up.
- `embedded-systems` - firmware, peripherals and power-state management.
- `robotics-control-engineering` - drives, motion control loops and actuators.
- `safety-critical-engineering` - hazard analysis and safety integrity.
- `numerical-methods` - solver accuracy for circuit and thermal simulation.
- `reliability-engineering` - failure rates and life prediction.
- `engineering-decisions` - recording design trade-offs.

## Reference files
- [Electrical worked calculations](references/electrical-calculations.md) - voltage drop, power budget, three-phase power, fault level, harmonics, derating and filter examples with verified numbers.

## Agent conduct and safety
- Never present an AI-generated design or calculation as approved professional engineering work.
- Do not change physical systems, production controls, protection settings or safety limits without authorization and qualified review.
- State assumptions, units, tolerances, boundary conditions, standards editions and model limitations.
- Distinguish analysis, simulation, verification, validation and certification.
- Escalate hazards, uncertainty and non-conformance to accountable domain specialists.

## Completion checklist
- [ ] Supply, environment, earthing system and applicable code editions are recorded with the reviewing authority.
- [ ] Power budget covers steady, peak and inrush with conversion efficiencies and explicit margin.
- [ ] Voltage drop, fault level, breaking capacity and minimum-fault disconnection are calculated with stated worst cases.
- [ ] Protection coordination, grounding, isolation, derating and EMC are addressed or explicitly deferred.
- [ ] Hazards and stored energy are identified with safety measures and lockout points.
- [ ] Calculations actually performed and tests not yet performed are stated honestly.
- [ ] Items needing qualified or licensed sign-off are listed.
