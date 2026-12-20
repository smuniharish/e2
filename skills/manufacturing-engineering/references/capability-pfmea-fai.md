# Capability, PFMEA and FAI

Numbers were recomputed with a script. Data values are illustrative; replace with real measurements and the customer's or organisation's acceptance criteria.

## 1. Process capability worked example

Characteristic: shaft diameter, specification 10.00 +/- 0.05 mm (LSL 9.95, USL 10.05). The process is in statistical control on an X-bar and R chart (25 subgroups of 5). Within-subgroup sigma estimated from R-bar / d2 = 0.010 mm; overall sample standard deviation of all 125 values = 0.013 mm; grand mean 10.012 mm.

| Index | Formula | Value |
|---|---|---|
| Cp | (10.05 - 9.95) / (6 x 0.010) | 1.67 |
| Cpu | (10.05 - 10.012) / (3 x 0.010) | 1.27 |
| Cpl | (10.012 - 9.95) / (3 x 0.010) | 2.07 |
| Cpk | min(Cpu, Cpl) | 1.27 |
| Pp | 0.10 / (6 x 0.013) | 1.28 |
| Ppk | min(0.038, 0.062) / (3 x 0.013) | 0.97 |

Interpretation:
- Cp 1.67 says the spread would fit comfortably if centred; Cpk 1.27 says the mean sits 0.012 mm high, consuming margin on the upper side.
- Expected out-of-spec fraction from the within-sigma normal model: upper tail 72 ppm, lower tail effectively zero.
- Ppk 0.97 is well below Cpk: the overall variation is larger than within-subgroup variation, which means drift or shifts between subgroups (tool wear, setups, material lots). Investigate before release; customers often judge long-term performance by Ppk.
- Action: re-centre the process at 10.000 mm (Cpk would approach Cp), and find the source of between-subgroup variation.

Reference table for a centred normal process:

| Cp = Cpk | Spec width in sigma | Expected out-of-spec |
|---|---|---|
| 1.00 | 6 | about 0.27 % (2700 ppm) |
| 1.33 | 8 | about 63 ppm |
| 1.67 | 10 | under 1 ppm |
| 2.00 | 12 | about 2 ppb |

## 2. Confidence bounds for Cpk

A point estimate from a small sample is optimistic. Using the normal approximation for a one-sided 95 % lower bound:
- Cpk_lower = Cpk_hat - 1.645 x sqrt(1 / (9 n) + Cpk_hat^2 / (2 (n - 1))).
- With Cpk_hat = 1.27 and n = 50: lower bound 1.04.
- With n = 125: lower bound 1.13.
A requirement of "Cpk at least 1.33 with 95 % confidence" is not met by either sample even though one might naively report 1.27 as close to 1.33. State n, the sigma estimator and the bound.

## 3. Capability study procedure

1. Confirm the measurement system is adequate (gauge R&R and bias; see the quality skill's SPC and MSA reference).
2. Collect rational subgroups over a period that includes normal sources of variation (shifts, operators, material lots, tool changes).
3. Plot control charts; remove only assignable causes you have found and fixed; do not delete inconvenient points.
4. Check distribution shape (histogram, normal probability plot); for non-normal characteristics (flatness, runout, concentricity bounded at zero) use a suitable distribution or a percentile-based method.
5. Compute Cp, Cpk (within) and Pp, Ppk (overall), with n and confidence bounds.
6. Compare against the requirement; record the decision, owner and follow-up.

## 4. Takt, OEE and rolled throughput yield

- Takt: one 450-minute shift of available time for 900 units per shift gives 27 000 s / 900 = 30 s per unit. Stations with cycle time above 30 s are bottlenecks; plan for losses by targeting station cycle times below takt.
- OEE: availability 90 %, performance 95 %, quality 98 % gives 0.90 x 0.95 x 0.98 = 83.8 %.
- Rolled throughput yield across four steps with first-pass yields 98 %, 95 %, 99 % and 97 %: 0.98 x 0.95 x 0.99 x 0.97 = 89.4 %. About one unit in ten needs rework or scrap somewhere, even though every step looks good on its own. Final yield after rework hides this; track first-pass yield.

## 5. PFMEA template and example

Columns: process step | function and requirement | failure mode | effect (on customer, next operation, safety) | severity S | cause | prevention control | occurrence O | detection control | detection D | action priority or RPN | recommended action | owner and date | result.

| Step | Failure mode | Effect | S | Cause | Prevention | O | Detection | D | RPN |
|---|---|---|---|---|---|---|---|---|---|
| Press-fit bearing | Bearing not fully seated | Noise, early wear; possible seizure | 8 | Press stroke set incorrectly | Stroke set-up sheet | 4 | Operator visual | 6 | 192 |
| Torque cover screws | Under-torque | Cover vibrates loose, cosmetic | 5 | Tool calibration drift | Calibration schedule | 6 | Audit sample | 3 | 90 |

Interpretation:
- The first line has high severity and weak detection; act even though RPN alone might not trigger a threshold. Use force-displacement monitoring with automatic reject (detection) and a hard stop on the press (prevention, lowering occurrence).
- Severity changes only through design or process change that removes the effect.
- Rating scales must be defined in the organisation's PFMEA procedure; ratings are relative within one analysis and should not be compared across unrelated analyses.

## 6. Control plan template

| Step | Characteristic | Special? | Specification | Method / gauge | Sample size and frequency | Control method | Reaction plan |
|---|---|---|---|---|---|---|---|
| Turn diameter | Shaft diameter | Yes | 10.00 +/- 0.05 mm | Digital micrometer, R&R verified | 5 parts per hour | X-bar and R chart | Stop, contain since last good subgroup, adjust, notify |
| Press-fit | Seating force and position | Yes | Window per drawing | Force-displacement monitor | 100 % | Automatic reject | Quarantine, review curve, maintenance |

Each line links to the PFMEA cause it controls. Reaction plans must say what happens to product already made since the last good check.

## 7. First-article inspection procedure

1. Confirm the first article was made with production tooling, processes, materials, operators and location.
2. Create a ballooned drawing numbering every characteristic, including notes, material, finish and marking requirements.
3. Record for each characteristic: requirement, measured value, gauge used and its calibration status, and pass or fail.
4. Attach material certificates, special-process certificates (heat treatment, plating, welding), and functional test results.
5. Record part number, revision, serial or lot, and the bill of materials or sub-tier part accountability.
6. Disposition non-conformances through the formal process; do not accept by concession without the authorised approver.
7. Repeat FAI (fully or for affected characteristics) after design changes, process or tooling changes, location changes, or a production gap defined by the customer or quality system.

Aerospace and other regulated sectors define FAI forms and triggers in their own standards; use the version the contract specifies.

## 8. Process selection table

| Process | Typical volume fit | Tolerance capability (indicative) | Strengths | Watch-outs |
|---|---|---|---|---|
| CNC machining | 1 to thousands | Tight | Flexible, no hard tooling | Cost per part, material waste |
| Injection moulding | Thousands to millions | Moderate | Low part cost at volume | Tool cost and lead time, shrink and warp |
| Die casting | Thousands up | Moderate; machine critical faces | Complex metal shapes | Porosity, tool cost |
| Sheet metal | Tens to millions | Moderate | Fast, low cost | Bend tolerances accumulate |
| Additive (polymer or metal) | 1 to hundreds | Process dependent | Complex geometry, no tooling | Anisotropy, surface, qualification |
| SMT PCB assembly | Tens up | Placement and solder process controlled | High throughput | Moisture sensitivity, stencil and profile control |

Indicative capability must be confirmed with the chosen supplier's demonstrated capability data.

Freshness: capability targets, PFMEA rating schemes and FAI requirements are set by customers and sector standards that change between editions; confirm the current contractual requirements; last reviewed 2026-12.
