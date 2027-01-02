# Stress, fatigue and tolerance worked examples

All numbers were recomputed with a script. Material properties are illustrative round values; always use minimum specified properties for the actual material, condition, temperature and product form, and have a qualified engineer check results.

## 1. Axial rod

A solid steel rod, diameter 10 mm, carries a static tensile load of 12 kN. Assumed minimum yield strength 250 MPa.
- Area A = pi x 10^2 / 4 = 78.54 mm2.
- Stress sigma = 12 000 / 78.54 = 152.8 MPa.
- FoS against yield = 250 / 152.8 = 1.64.
Whether 1.64 is acceptable depends on the governing specification, load certainty and consequence; for a lifting application it would very likely be inadequate.

## 2. Cantilever bending and deflection

Aluminium alloy bar, assumed yield 276 MPa and E = 69 GPa, length 300 mm, tip load 500 N, rectangular section width b = 20 mm.
- Root moment M = 500 x 300 = 150 000 N mm.

| Height h | I = b h^3 / 12 | sigma = M (h/2) / I | FoS (yield) | Tip deflection F L^3 / (3 E I) |
|---|---|---|---|---|
| 10 mm | 1 667 mm4 | 450 MPa | 0.61 (fails) | 39.1 mm (outside small-deflection theory) |
| 20 mm | 13 333 mm4 | 112.5 MPa | 2.45 | 4.89 mm |

Doubling height multiplies I by eight, divides bending stress by four and deflection by eight. Check stiffness requirements as well as strength; deflection often governs. Add the stress concentration at the root fillet if the load is cyclic.

## 3. Euler buckling of a strut

Solid steel strut, diameter 20 mm, length 1000 mm, pinned at both ends (effective length factor K = 1), E = 200 GPa, applied load 5 kN.
- I = pi x 20^4 / 64 = 7 854 mm4.
- P_cr = pi^2 x 200 000 x 7 854 / 1000^2 = 15.5 kN.
- Buckling FoS = 15.5 / 5 = 3.1, while the direct compressive stress is only 15.9 MPa.
Euler applies to slender members; for intermediate slenderness use an inelastic column method, and remember that real end fixity, initial crookedness and eccentric loading reduce capacity.

## 4. Thermal effects

- Fully constrained steel bar, E = 200 GPa, alpha = 12e-6 per K, temperature rise 60 K: sigma = 200 000 x 12e-6 x 60 = 144 MPa of compression, without any external load.
- Differential expansion over 500 mm for a 60 K rise: aluminium (alpha about 23e-6 per K) grows 0.69 mm, steel 0.36 mm, mismatch 0.33 mm. A bolted aluminium cover on a steel frame needs slotted holes, compliant joints or matched materials.

## 5. Fatigue with mean stress (modified Goodman)

A machined steel shaft feature: ultimate strength S_ut = 600 MPa, yield S_y = 450 MPa. Alternating stress sigma_a = 100 MPa and mean stress sigma_m = 150 MPa at the notch (already including the fatigue stress concentration factor).

1. Uncorrected endurance estimate S_e_prime = 0.5 x 600 = 300 MPa (a common estimate for steels below about 1400 MPa; test data is better).
2. Surface factor for a machined finish using a common empirical fit k_a = 4.51 x S_ut^-0.265 = 0.828.
3. Size factor assumed k_b = 0.9; load, temperature and reliability factors taken as 1 here (state them explicitly in real work, and use a reliability factor below 1 when you need better than median survival).
4. Corrected endurance limit S_e = 0.828 x 0.9 x 300 = 223.5 MPa.
5. Goodman: 1 / n = 100 / 223.5 + 150 / 600, so n = 1.43.
6. First-cycle yield check: n_y = 450 / (100 + 150) = 1.80.

The design is governed by fatigue (1.43), not static yield. Ways to improve: larger fillet radius (lower Kt), better surface finish, shot peening, lower mean stress, or a stronger material. Aluminium alloys have no true endurance limit; use fatigue strength at the required number of cycles.

## 6. Tolerance stack-up: worst case, RSS and Monte Carlo

Three spacers, each 15.90 +/- 0.05 mm, sit in a housing pocket 48.00 +/- 0.10 mm. The functional requirement is a gap of at least 0.10 mm.

Loop: gap = housing - (spacer1 + spacer2 + spacer3).
- Nominal gap = 48.00 - 47.70 = 0.30 mm.

Worst case:
- Total tolerance = 0.10 + 3 x 0.05 = 0.25 mm.
- Gap range 0.05 to 0.55 mm. Minimum 0.05 mm violates the 0.10 mm requirement.

RSS (independent, centred, normal, tolerance = 3 sigma):
- Total tolerance = sqrt(0.10^2 + 3 x 0.05^2) = 0.132 mm.
- Predicted range 0.168 to 0.432 mm. Meets the requirement statistically.
- Gap standard deviation = 0.132 / 3 = 0.0441 mm; probability of gap below 0.10 mm is about 2.9 parts per million.

Monte Carlo (200 000 assemblies, same assumptions) reproduced a standard deviation of 0.0441 mm. It saw one assembly below 0.10 mm, consistent with the analytic tail but showing that rare-tail estimates need many more samples than the expected failure count.

Sensitivity to process shift: if the housing process runs 0.05 mm small on average (still within tolerance), the probability of a gap below 0.10 mm rises to about 335 parts per million, more than a hundredfold increase.

Decision:
- If the gap protects safety or the volume is low, design to worst case: change the nominal pocket to 48.05 mm, or tighten the housing tolerance to +/- 0.05 mm.
- If volume is high and both processes are demonstrated capable and centred (see `manufacturing-engineering` for Cpk), RSS may be accepted with a monitored process.
- Record method, assumptions (distribution, independence, centring) and the decision owner.

## 7. GD&T concepts for reviewers

- **Datums** establish a reference frame that constrains degrees of freedom in the order the part locates in assembly (primary, secondary, tertiary); choose datum features that are functional and accessible for inspection.
- **Form** controls (flatness, straightness, circularity, cylindricity) need no datum; **orientation** (perpendicularity, parallelism, angularity) and **location** (position) usually reference datums; **profile** can control size, form, orientation and location of surfaces together; **runout** controls rotating features relative to an axis.
- **Position with material condition modifiers**: at maximum material condition, a hole that departs from its smallest size gains bonus position tolerance equal to the departure; this enables functional gauging and lower cost.
- **Feature of size rules** link size limits to form; know which default rule the drawing standard applies and whether independency is invoked.
- Every tolerance should be traceable to a function (fit, seal, alignment, appearance) and matched to process capability.
- Name the governing drawing standard and edition on the drawing; interpretation differs between standards systems and editions.

## 8. FEA credibility checklist

1. Geometry simplifications listed and justified (fillets kept at critical features).
2. Material model appropriate: linear elastic only if stresses stay below yield; non-linear otherwise.
3. Boundary conditions represent real support stiffness; sensitivity checked with alternative constraint sets.
4. Loads applied as distributed as in reality; no point loads causing artificial singularities at evaluation points.
5. Mesh convergence: refine at the critical region until the quantity of interest changes by less than an agreed amount (for example 2 to 5 percent).
6. Reaction forces balance applied loads.
7. Hand calculation brackets the result; differences explained.
8. Validation: strain gauge, deflection or modal test correlation, with uncertainty, before using the model for decisions with safety consequence.
9. Model, inputs, solver version and results archived under configuration control.

## 9. Material selection quick method

1. Write the function, objective (minimum mass, cost, deflection) and constraints (strength, stiffness, temperature, corrosion, manufacturability).
2. Screen out materials that fail any hard constraint.
3. Rank survivors by a performance index; for a light, stiff beam in bending: with fixed section dimensions the index is E / rho; with fixed width and free height it is E^(1/3) / rho; for a tie in tension it is E / rho (derive the index for your actual geometry and constraints).
4. Check secondary properties: fatigue, fracture toughness, creep, galvanic compatibility, availability, cost, recyclability.
5. Document the choice and the rejected alternatives.

## 10. Additively manufactured parts

Printing processes and design rules are in `manufacturing-engineering` ([design-for-additive-manufacturing.md](../../manufacturing-engineering/references/design-for-additive-manufacturing.md)). For analysis:

- **Anisotropy:** material-extrusion (FDM) parts are weakest across layers; strength in the build (Z) direction can be a fraction of in-plane strength, and depends on temperature, layer height and material. Use data measured in the actual build orientation, or test coupons printed with the production profile, not the filament maker's in-plane values.
- **Tolerance stack-ups:** use the process capability measured from coupons (section 6 methods apply), and include shrinkage and post-cure change for resins.
- **Snap fits:** for a straight cantilever snap of constant rectangular section, the maximum strain at the root is approximately epsilon = 1.5 x y x t / L^2, where y is the deflection, t the thickness at the root and L the beam length. Example: y = 1.5 mm, t = 1.2 mm, L = 15 mm gives epsilon = 1.5 x 1.5 x 1.2 / 225 = 0.012 (1.2 %). Compare with the allowable strain for the material, reduced for printed parts and for repeated assembly, and print the beam with its length in the layer plane so bending stress runs along the layers, not across layer interfaces.
- **Fatigue and creep:** printed polymers creep under sustained load and fatigue at layer interfaces; avoid permanent preload on printed clips and test cyclic parts.

Freshness: drawing standards, material specifications and empirical fatigue factors vary by edition and source; confirm against the project's governing documents; last reviewed 2026-12.
