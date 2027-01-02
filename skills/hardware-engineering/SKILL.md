---
name: hardware-engineering
description: Design, review and bring up electronic and electromechanical hardware - requirements and budgets, schematic and PCB design review (power integrity and decoupling, signal integrity, grounding, thermal), component selection with derating, lifecycle and obsolescence risk, design for test and manufacture, staged bring-up, characterisation and revision control - with escalation to qualified engineers. Use when reviewing a schematic or layout, selecting or substituting parts, planning board bring-up or design verification, investigating a hardware fault, or preparing a manufacturing handoff.
---

# Hardware Engineering

## Purpose
Produce hardware that works across its full tolerance, temperature and lifetime envelope, can be built and tested in volume, and can still be sourced years from now. The skill gives an agent the review checklists, calculations and bring-up discipline to find defects on paper before they become respins, and to report evidence honestly rather than asserting that a design is correct.

## When to use
- Reviewing schematics, PCB stack-ups and layouts before fabrication.
- Selecting, derating or substituting components; assessing lifecycle, sole-source and obsolescence risk.
- Planning first power-on, bring-up, characterisation and design verification testing.
- Debugging a board that fails, resets, runs hot, is noisy or fails EMC.
- Preparing a manufacturing and test handoff, or assessing the impact of an engineering change.
- Intended users: hardware, electronics and test engineers, and agents assisting design reviews.

## Scope and non-goals
- Covers board- and device-level electronics: power tree, decoupling, interfaces, signal integrity, thermal, test access, component risk and bring-up.
- System-level power distribution, protection coordination and installation belong to `electrical-engineering`.
- Firmware, drivers and boot code belong to `embedded-systems`; enclosures and mechanical stress to `mechanical-engineering`; production process capability to `manufacturing-engineering`.
- Safety integrity analysis belongs to `safety-critical-engineering`; field failure statistics to `reliability-engineering`.
- Out of scope: certifying regulatory compliance, approving production release, or operating test equipment on energised high-voltage circuits.

## Required inputs and context
- Product requirements: functions, interfaces, operating and storage temperature, supply range, size, cost, volume, service life, target markets and certifications.
- Schematic, BOM with manufacturer part numbers, layout files or images, stack-up, fabrication and assembly notes.
- Datasheets and errata for critical parts; reference designs used; prior revision issues.
- Firmware assumptions (boot straps, clock configuration, power sequencing) and test strategy.
- Supply-chain data: lifecycle status, lead time, number of sources, alternates approved.

## Key concepts
- **Power integrity (PI)**: keep rail impedance below a target from DC to the highest significant load-current frequency. Target impedance is approximately allowed ripple voltage divided by transient current step.
- **Decoupling**: bulk capacitors cover low frequencies, ceramics the middle, and plane capacitance and package the highest; every capacitor has equivalent series inductance (ESL) and resistance (ESR) and stops being capacitive above its self-resonant frequency. Mounting inductance (vias, trace) often dominates ESL.
- **Signal integrity (SI)**: edge rate, not clock rate, determines when traces behave as transmission lines. Controlled impedance, termination, continuous return paths and length matching control reflections, crosstalk and timing.
- **Return path**: high-frequency return current flows directly under the signal trace in the adjacent reference plane; splits and gaps force detours that radiate and couple.
- **Thermal path**: junction temperature = ambient + power x thermal resistance. Datasheet junction-to-ambient values are measured on a standard test board and rarely match your design.
- **Derating**: run parts below rated voltage, current, power and temperature with documented margins.
- **Lifecycle status**: active, not recommended for new designs, last-time-buy announced, obsolete. Product change notices (PCN) and end-of-life notices (EOL) drive action.
- **Design for test (DFT)**: test points, boundary scan, programming and debug access, and self-test that let production find defects quickly.
- **Bring-up**: staged, current-limited first power-on followed by rail, clock, reset, debug and interface verification before full functional test.

## Workflow
1. **Capture requirements and budgets.** Power (per rail, per mode), thermal, timing, signal-integrity, EMC, mass, cost and lifetime budgets with margins and owners.
2. **Review the architecture and power tree.** Sequencing, inrush, protection, current per rail at worst case, converter efficiency and dissipation.
3. **Select components.** Check ratings against worst-case stress with derating, temperature grade, lifecycle status, second sources, lead time, footprint compatibility and errata.
4. **Review the schematic.** Pin-by-pin for critical ICs: power and ground pins, straps, reset and clock, unused pins tied correctly, pull-ups sized, protection on external interfaces, polarity and reference designators consistent with the BOM.
5. **Review power integrity and decoupling.** Compute target impedance, verify bulk energy for load steps, place ceramics close with low-inductance mounting, check converter loop areas and feedback routing.
6. **Review layout for SI, EMC and grounding.** Stack-up and controlled impedance, continuous return planes under fast signals, no traces over plane splits, differential pairs coupled and matched, clock and switching nodes short and shielded, connectors filtered at the boundary.
7. **Review thermal design.** Estimate dissipation per part, junction temperatures at maximum ambient, copper area and vias for heat spreading, airflow and enclosure effects.
8. **Review DFT and DFM.** Test points per net class, programming access, fiducials, component spacing, polarity marks, panelisation and assembly-house rules; route process questions to `manufacturing-engineering`.
9. **Plan bring-up and verification.** Write the bring-up procedure, design verification test list (functional, margin, thermal, EMC pre-scan, environmental) with pass criteria before boards arrive.
10. **Execute staged bring-up.** Inspect, measure rail impedance unpowered, power with current limit, verify rails, sequencing, clocks and reset, then debug access and interfaces one at a time; log every measurement.
11. **Characterise across corners.** Voltage, temperature and part-tolerance corners; compare measurements with budgets and simulations; record deviations as issues.
12. **Control revisions and changes.** Maintain errata and rework lists, assess every substitution or change for firmware, safety, EMC, certification and test impact, and update the BOM and drawings under configuration control.

## Decision guidance
| Choice | Option A | Option B | Choose by |
|---|---|---|---|
| Rail regulation | Linear regulator | Switching converter | Dissipation (V_in - V_out) x I versus noise needs; linear is quiet but wasteful at large headroom |
| Decoupling strategy | Many identical values | Mixed values plus planes | Measured or simulated impedance against target; avoid anti-resonance peaks |
| Interconnect | Single-ended | Differential | Noise environment, distance, data rate |
| Termination | Series at source | Parallel at load | Point-to-point and drive strength versus multi-drop and power budget |
| Part source | Single source, best spec | Multi-source, slightly worse spec | Product life, volume, regulatory requalification cost |
| Package | Leaded | Fine-pitch or BGA | Thermal and size versus inspection (X-ray), rework and test access |

- Electrical length matters when the trace delay exceeds roughly one sixth of the rise time (a rule of thumb; use simulation for high-speed buses).
- If a linear regulator's junction temperature at maximum ambient exceeds the derated limit, switch to a converter or add heat-spreading before layout, not after.
- Prefer parts with at least two qualified sources and active lifecycle status for new designs; record justification for every exception.
- A substitution is a design change: re-run derating, footprint, thermal and firmware checks and decide whether requalification is needed.

## Core practices
- **Must:** Derive the required safety integrity from hazard analysis, and apply lifecycle activities and verification depth proportional to that integrity level.
- **Should:** Select parts with documented screening, qualification and derating appropriate to the mission environment, and keep a stress analysis that shows each part's applied stress against its derated limit.
- **Should:** Verify circuit behaviour by analysis and measurement across tolerance and temperature corners, treating simulation as a hypothesis to be confirmed on hardware.
- **Should:** Work from stakeholder needs through requirements, architecture, integration, verification and validation, with technical reviews and trade studies at each gate.
- **Must:** Run work as a managed process: plan it, do it, check it against objectives, and act on the results to improve.

## Implementation patterns
Key formulas (worked numbers in the reference):
- Target impedance: Z_target = V_rail x ripple_fraction / I_step (1.0 V, 3 %, 2 A step gives 15 milliohm).
- Bulk capacitance for a load step before the regulator responds: C >= I x dt / dV.
- Capacitor self-resonance: f_srf = 1 / (2 pi sqrt(L_esl x C)).
- Propagation velocity: v = c / sqrt(e_eff); about 173 mm/ns for e_eff = 3.0.
- Junction temperature: T_j = T_a + P x theta_ja; linear regulator P = (V_in - V_out) x I_out.
- Series reliability: failure rates add; MTBF = 1e9 / total FIT (constant-rate assumption).

Bring-up log format (one row per measurement):
```text
board_sn, rev, step, net_or_signal, instrument, expected, measured, pass, note
B003, A2, rails, VDD_1V0, DMM, 1.00 +/-0.03 V, 1.004 V, Y, at 20 degC
```

## Verification and acceptance
- Schematic review checklist completed with every finding closed or accepted with rationale.
- Power budget per rail with worst-case current, efficiency and dissipation; rail impedance meets target by simulation or measurement.
- Derating and stress analysis covers all power, protection and safety-relevant parts.
- Thermal estimate and measured temperatures at maximum ambient are below derated limits.
- Bring-up log shows every rail, clock, reset and interface verified on at least the agreed number of boards.
- Design verification results recorded across voltage and temperature corners with pass or fail against stated criteria.
- EMC pre-compliance scan performed or explicitly scheduled before formal testing.
- Lifecycle report: no obsolete or end-of-life parts without a mitigation (alternate, last-time buy, redesign).
- Test coverage estimate for production (net and component coverage) agreed with manufacturing.

## Common failure modes
- **Board resets under load** -> rail droop from insufficient bulk or high mounting inductance -> measure rail during load step; add capacitance or shorten loops.
- **Converter unstable or noisy** -> poor layout of hot loop or feedback, wrong output capacitor ESR -> follow loop-area guidance; check phase margin.
- **Radiated emission failure** -> traces crossing plane splits, unfiltered cables, fast edges -> restore return paths; filter at connectors; slow edges.
- **Overheating regulator** -> linear regulator with large headroom -> recompute dissipation; use switching converter.
- **Part goes end-of-life mid-production** -> no lifecycle monitoring -> monitor PCN/EOL notices; qualify alternates early; plan last-time buys.
- **Unreviewed substitution** -> different internal behaviour or ratings -> treat substitutions as changes with full checks.
- **Untestable board** -> no test points or debug access -> include DFT in schematic review, not after layout.
- **Typical values treated as guaranteed** -> failures at corners -> design to minimum and maximum datasheet limits.

## Troubleshooting
- Unpowered: measure resistance of each rail to ground to find shorts before applying power.
- Powered: use a current-limited bench supply; a thermal camera finds shorted parts quickly. If current reaches the limit or a part heats, remove power at once, do not raise the limit to "see what happens", tag the board and continue diagnosis unpowered.
- No boot: check rails, reset release timing, clock presence and amplitude, boot-strap levels, then debug-port connectivity.
- Intermittent faults: correlate with temperature (freeze spray, heat gun under control), vibration and supply variation; check solder joints under magnification or X-ray.

## Security, reliability and performance
- Protect debug ports, boot configuration and programming interfaces in production (lock or authenticate) according to the product threat model; coordinate with `embedded-systems`.
- Reliability is dominated by thermal stress, voltage stress and solder-joint fatigue; budget temperature margin first.
- Performance claims (bandwidth, noise, power) require measurement on production-representative boards.

## Escalation and limitations
- Safety-relevant circuits, mains-connected designs, medical, automotive or aerospace hardware require qualified review and the applicable certification route.
- Stop and escalate when a design depends on unverified datasheet assumptions, when tests reveal stress beyond derated limits, or when a change would affect certification.
- This skill cannot certify EMC, safety or regulatory compliance, or approve production release.
- Fabrication release, prototype or production component orders and last-time buys commit money and are hard to reverse; they need approval from the design owner and budget holder.

## Expected output
Hardware requirements and budgets; schematic and layout review findings; power-integrity, thermal and derating analysis; component lifecycle and sourcing risk register; DFT and bring-up plan; bring-up and characterisation log; design verification report; change and revision record; manufacturing handoff notes.

## Related skills
- `electrical-engineering` - system power distribution, protection and grounding.
- `embedded-systems` - firmware, boot, drivers and debug security.
- `mechanical-engineering` - enclosure, thermal paths and mechanical stress.
- `manufacturing-engineering` - assembly process, test strategy and capability.
- `reliability-engineering` - failure rates, life testing and field data.
- `safety-critical-engineering` - safety integrity and hazard analysis.
- `supply-chain-management` - sourcing, lead times and supplier risk.
- `hardware-description-engineering` - RTL design and verification in SystemVerilog, Verilog and VHDL, including CDC, formal, synthesis and timing.

## Reference files
- [PCB review and bring-up](references/pcb-review-and-bringup.md) - power-integrity, signal-integrity and thermal calculations, review checklist, lifecycle risk method and staged bring-up procedure.

## Agent conduct and safety
- Never present an AI-generated design or calculation as approved professional engineering work.
- Do not change physical systems, production controls, protection settings or safety limits without authorization and qualified review.
- State assumptions, units, tolerances, boundary conditions, standards editions and model limitations.
- Distinguish analysis, simulation, verification, validation and certification.
- Escalate hazards, uncertainty and non-conformance to accountable domain specialists.

## Completion checklist
- [ ] Requirements, operating envelope and budgets are recorded with margins.
- [ ] Schematic, power integrity, layout, thermal and DFT reviews are complete with findings tracked.
- [ ] Derating and lifecycle risk are documented for every critical part.
- [ ] Bring-up and verification were performed as logged, or are clearly marked as planned.
- [ ] Changes and substitutions were assessed for firmware, safety, EMC, certification and test impact.
- [ ] Items needing qualified review or certification are listed.
