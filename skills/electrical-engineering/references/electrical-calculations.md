# Electrical worked calculations

Every number below was recomputed with a short script before publication. Values for resistivity, efficiency, impedance and harmonic content are illustrative inputs; replace them with datasheet, survey or measured values for real work, and have a qualified engineer check the result.

## 1. DC feeder voltage drop and conductor choice

Problem: a 24 V DC bus feeds a 10 A load 15 m away (one way) through copper cable. The load tolerates a 3 % drop.

Inputs: rho (copper, 20 degC) = 0.0172 ohm mm2/m; temperature coefficient alpha = 0.00393 per K.

Step 1 - try 2.5 mm2:
- Round-trip resistance R = 0.0172 x (2 x 15) / 2.5 = 0.2064 ohm.
- Drop = 10 x 0.2064 = 2.064 V, which is 8.6 % of 24 V. Fails the 3 % budget.

Step 2 - minimum area for 3 %:
- Allowed drop = 0.03 x 24 = 0.72 V, so R must be at most 0.072 ohm.
- A_min = 0.0172 x 30 / 0.072 = 7.17 mm2, so the next standard size is 10 mm2.

Step 3 - check 10 mm2 hot:
- At 20 degC: R = 0.0516 ohm, drop 0.516 V (2.15 %), loss 5.16 W.
- At 70 degC conductor temperature: factor 1 + 0.00393 x 50 = 1.1965; drop 0.617 V (2.57 %), loss 6.17 W. Still inside 3 %.

Lessons: voltage drop, not ampacity, often decides low-voltage DC cable size; always check at the hot conductor temperature and at peak current; ampacity and installation correction factors from the applicable code must still be checked separately.

## 2. Power budget through conversion stages

A 24 V input feeds two buck converters:

| Rail | Load | Output power | Efficiency | Input power |
|---|---|---|---|---|
| 3.3 V | 1.2 A | 3.96 W | 90 % | 4.40 W |
| 5.0 V | 0.8 A | 4.00 W | 88 % | 4.55 W |
| Total | | 7.96 W | | 8.95 W |

- Input current at 24 V = 8.95 / 24 = 0.373 A.
- With a 20 % design margin: 10.73 W, 0.447 A. Size the upstream supply, connector and protection on this figure and on inrush, not on 7.96 W.
- At minimum input voltage the input current rises for the same power; repeat the check at the lowest specified input (for example 18 V gives about 0.60 A with margin).

Budget hygiene:
- Use datasheet maximum load currents or measured peaks, not typicals.
- Use efficiency at the actual load point; converters are often much less efficient at light load.
- Keep separate columns for steady state, peak and standby so energy (battery life) and peak (protection, sizing) are both visible.

## 3. Balanced three-phase load

A 400 V line-to-line, 32 A per phase load with power factor 0.85:
- Apparent power S = sqrt(3) x 400 x 32 = 22.17 kVA.
- Real power P = S x 0.85 = 18.84 kW.

Use S (kVA) for conductor, transformer and generator sizing; use P (kW) for energy and heat; check power factor correction only after harmonic content is known, because capacitors can resonate with harmonic sources.

## 4. Prospective fault current behind a transformer

A 500 kVA, 400 V transformer with 5 % impedance, assuming an infinite upstream source (conservative for breaking capacity):
- Full-load current I_fl = 500 000 / (sqrt(3) x 400) = 721.7 A.
- Prospective three-phase fault at the terminals I_sc = 721.7 / 0.05 = 14.43 kA.

Consequences:
- Every device at the main bus needs a breaking capacity above 14.43 kA (a 10 kA device is unacceptable).
- Downstream, cable impedance reduces the fault level; the minimum fault (single-phase to earth at the end of the longest circuit) must still exceed the device's instantaneous or required disconnection threshold.
- For a real study, include upstream source impedance, motor contribution, cable reactance and the applicable calculation method; this simplified estimate is a sanity check, not a protection study.

## 5. Harmonic distortion and neutral loading

Measured phase current spectrum (fundamental 100 A): 5th 30 A, 7th 15 A, 11th 8 A, 13th 5 A.
- THD = sqrt(30^2 + 15^2 + 8^2 + 5^2) / 100 = 34.8 %.
- True RMS current = sqrt(100^2 + 30^2 + 15^2 + 8^2 + 5^2) = 105.9 A. Conductors and transformers heat on 105.9 A, not 100 A.
- These harmonics are not triplen, so they largely cancel in a balanced neutral. Single-phase rectifier loads produce strong 3rd harmonics, which add in the neutral; neutral current can then exceed phase current.

Actions: measure with a true-RMS power-quality analyser over a representative period; compare against the utility or installation limits that apply (check the current edition); consider line reactors, passive or active filters, or active front ends.

## 6. Component derating

Derating policy example (illustrative values; adopt the project's own policy):

| Part | Rated | Policy | Applied stress | Ratio | Result |
|---|---|---|---|---|---|
| Film resistor | 0.25 W | at most 50 % power | 0.20 W | 80 % | Fails - use 0.5 W part (40 %) |
| Ceramic capacitor | 50 V | at most 50 % voltage | 24 V bus + 2 V ripple | 52 % | Marginal - use 100 V rating, also check DC-bias capacitance loss |
| Electrolytic capacitor | 105 degC | life at hotspot | 75 degC hotspot | | Estimate life from datasheet life model |
| MOSFET | 60 V | at most 80 % of V_DS | 48 V + 10 V spike | 97 % | Fails - snubber or 80-100 V part |
| Connector contact | 5 A | at most 70 % at max ambient | 4 A | 80 % | Fails - parallel contacts or higher rating |

Record the stress ratio for each stressed part and justify any exception. Transient stresses (spikes, surge, inrush) count, not just steady values.

## 7. Filters and edge rates

- RC low-pass corner: R = 1 kohm, C = 100 nF gives f_c = 1 / (2 pi x 1000 x 100e-9) = 1.59 kHz.
- Signal bandwidth from edge rate: a 1 ns rise time has significant content up to about 0.35 / 1 ns = 350 MHz. EMC and signal-integrity concerns scale with edge rate, not clock frequency; slowing edges that do not need to be fast is often the cheapest fix.

## 8. Grounding and isolation review checklist

- Protective earth: every exposed conductive part bonded; continuity path sized for the fault current until clearance; no protective earth broken by hinges, paint or removable panels without bonding straps.
- Earthing system identified (for example TN-S, TN-C-S, TT, IT) because it changes fault loop impedance and RCD requirements.
- Functional or signal reference defined separately from protective earth; one intentional connection point where a star reference is used.
- Isolation barriers: working voltage, impulse category, pollution degree and altitude recorded; creepage and clearance taken from the applicable product standard tables, not from memory.
- Stored energy: discharge time to a safe voltage calculated (for an RC discharge, t = R C ln(V0 / V_safe)) and verified by measurement.
- Lockout/tagout points shown on drawings; isolation verified before work by a competent person.

## 9. Sanity-check script

```python
import math
rho, alpha = 0.0172, 0.00393
def drop(i, l, a, t=20):
    r = rho * 2 * l / a * (1 + alpha * (t - 20))
    return i * r
assert abs(drop(10, 15, 2.5) - 2.064) < 1e-3
i_fl = 500e3 / (math.sqrt(3) * 400)
assert abs(i_fl / 0.05 - 14433.8) < 1
thd = math.sqrt(30**2 + 15**2 + 8**2 + 5**2) / 100
assert abs(thd - 0.3484) < 1e-3
print("ok")
```

Freshness: protection, earthing, test-voltage and harmonic limits depend on the jurisdiction and edition of the applicable code or standard; look them up for each project; last reviewed 2026-12.
