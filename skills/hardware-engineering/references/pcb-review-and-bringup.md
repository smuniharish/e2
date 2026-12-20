# PCB review and bring-up

Worked numbers below were recomputed with a script. Component values, ESL, dielectric constants and thermal resistances are illustrative; use the actual datasheets, stack-up and measurements.

## 1. Power integrity and decoupling

### Target impedance
A 1.0 V core rail allows 3 % ripple and sees a 2 A load step.
- Z_target = 1.0 x 0.03 / 2 = 0.015 ohm (15 milliohm).
- The power-delivery network (regulator, bulk, ceramics, planes) must stay at or below about 15 milliohm from DC up to the frequency content of the load step. Above the regulator's control bandwidth, capacitors and planes carry the load alone.

### Bulk capacitance for the regulator response gap
If the regulator needs about 1 us to respond and the allowed droop is 30 mV:
- C >= I x dt / dV = 2 x 1e-6 / 0.03 = 66.7 uF of effective capacitance (after DC-bias and temperature derating for ceramics).

### Self-resonance and mounting inductance
- 100 nF with 0.5 nH total ESL: f_srf = 1 / (2 pi sqrt(0.5e-9 x 100e-9)) = 22.5 MHz.
- The same capacitor with 1.5 nH (long trace plus one via pair): 13.0 MHz.
Mounting inductance moves resonance down and raises impedance above it; short, wide connections and via-in-pad or adjacent vias matter as much as capacitor value.

### Decoupling review checklist
- Every power pin has its intended capacitor, placed on the shortest path between pin and plane.
- Ceramic capacitance derated for DC bias and temperature (class II dielectrics can lose most of their capacitance at rated voltage).
- Mixed values checked for anti-resonance peaks in the combined impedance; simulate or measure where the margin is tight.
- Converter input and output hot loops minimal; feedback trace routed away from the switch node and sensed at the load if remote sensing is used.

## 2. Signal integrity

### When is a trace a transmission line?
- Rise time 1 ns gives a knee bandwidth near 0.35 / 1 ns = 350 MHz.
- Propagation velocity v = c / sqrt(e_eff). With e_eff = 3.0 (typical outer-layer microstrip on FR-4 class laminate) v = 173 mm/ns; with e_eff = 4.2 (stripline) v = 146 mm/ns.
- Rule of thumb: treat as a transmission line when one-way delay exceeds about rise time / 6. For tr = 1 ns: about 29 mm (microstrip) or 24 mm (stripline). Longer traces need controlled impedance and termination.

### Layout review checklist
- Stack-up specifies impedance targets (for example 50 ohm single-ended, 90 or 100 ohm differential as the interface requires) and the fabricator has confirmed achievable geometry.
- Fast signals reference a continuous plane; no crossing of plane splits or voids; layer changes have nearby return vias or stitching capacitors when references differ.
- Differential pairs routed tightly coupled, length-matched within the interface's skew budget, with symmetric breakouts.
- Clocks and switching nodes are short, away from board edges and connectors.
- Termination matches topology: series at the source for point-to-point, parallel or Thevenin at the end for multi-drop.
- Crosstalk spacing: aggressors separated (a common starting point is three trace widths) or separated by a ground.
- External connectors have ESD protection and filtering placed at the connector, with a short return to chassis or ground as designed.

## 3. Thermal

### Linear regulator versus buck converter
5 V to 3.3 V at 0.5 A, theta_ja = 60 degC/W (from the datasheet test board; your board may differ).
- Linear: P = (5 - 3.3) x 0.5 = 0.85 W. T_j at 50 degC ambient = 50 + 0.85 x 60 = 101 degC; at 70 degC ambient = 121 degC, which exceeds a 110 degC derated limit for a 125 degC part.
- Buck at 90 % efficiency: loss = 3.3 x 0.5 x (1/0.9 - 1) = 0.18 W; T_j about 61 degC at 50 degC ambient (with the same theta_ja assumption).
Decision: the linear regulator fails the derated limit at maximum ambient; choose the converter, or add copper area and verify with measurement, or reduce headroom with a pre-regulator.

### Thermal review checklist
- Dissipation listed per part at worst-case load and supply.
- Junction temperatures computed at maximum ambient plus enclosure rise; compared against derated limits.
- Exposed pads soldered with thermal vias; copper spreading area sufficient; heat not dumped into temperature-sensitive parts (crystals, electrolytics, sensors).
- Measured with thermocouples or a thermal camera at maximum load and ambient during design verification.

## 4. Component selection, lifecycle and obsolescence

### Selection criteria
1. Electrical ratings meet derated worst-case stress, including transients.
2. Temperature grade covers operating range plus self-heating.
3. Lifecycle status active; manufacturer roadmap not signalling end-of-life.
4. At least two qualified sources or a pin-compatible alternate, or a recorded exception.
5. Lead time and stock acceptable for the production plan.
6. Errata reviewed and work-arounds captured.
7. Qualification appropriate for the market (for example automotive or space grades) where required.

### Lifecycle risk register columns
`part`, `function`, `lifecycle_status`, `sources`, `lead_time_weeks`, `pcn_or_eol_date`, `impact_if_lost`, `mitigation`, `owner`, `review_date`.

### Last-time-buy estimate
Annual demand 1200 units, four years of remaining production, 10 % allowance for scrap and yield, 50 units for service spares:
- LTB = 1200 x 4 x 1.10 + 50 = 5330 units.
Also consider storage conditions, moisture sensitivity, solderability shelf life and the cash tied up versus the cost of redesign.

### Failure-rate roll-up (constant-rate assumption)
Part failure rates in FIT (failures per 1e9 hours): 50, 20, 12 x 5, 100, 10. Total 240 FIT, so MTBF = 1e9 / 240 = 4.17 million hours. Use prediction only for comparison and allocation; field and test data take precedence. Route detailed reliability work to `reliability-engineering`.

## 5. Design for test

- Test point per net needed for in-circuit or flying-probe test, on one side where possible, with spacing agreed with the test house.
- Boundary-scan chain for dense digital parts; chain integrity tested first.
- Programming and debug header or pads accessible in the fixture; production lock procedure defined.
- Built-in self-test for rails, memory and interfaces with machine-readable results.
- Coverage estimate: list each defect class (opens, shorts, wrong part, missing part, polarity, functional) and which test detects it.

## 6. Staged bring-up procedure

1. Visual and X-ray (for BGAs) inspection; confirm build matches BOM revision and rework list.
2. Unpowered rail-to-ground resistance on every rail; compare with a known-good board or expected value; investigate low readings.
3. Set a current-limited bench supply slightly above the expected idle current; power up; watch current and look for hot spots with a thermal camera.
4. Measure each rail at no load: voltage, ripple, start-up ramp and sequencing order against requirements.
5. Verify reset release and clock presence, frequency and amplitude.
6. Connect debug; read device identifiers; run minimal firmware (blink, UART print).
7. Bring up interfaces one at a time: memory test, then high-speed links with eye or error-rate checks, then peripherals.
8. Apply load steps and measure rail droop against the target-impedance budget.
9. Record all measurements in the bring-up log with board serial, revision and instrument used.
10. Raise defects for every deviation; do not silently rework without updating the rework list.

## 7. Change impact checklist

For any component substitution, layout change or supplier change, answer: does it alter ratings, footprint, thermal behaviour, timing, firmware configuration, EMC behaviour, safety-relevant function, certification evidence, test programs or calibration? Any yes triggers re-verification of the affected items and, where certification is affected, the certifier's change process.

Freshness: lifecycle status, lead times and dielectric behaviour vary by manufacturer and date; check current manufacturer data for every design; last reviewed 2026-12.
