# LCA, Greenhouse-Gas Scopes and Eco-design

Numbers were recomputed with a script. Emission factors and device data are illustrative only, chosen to show method; replace them with sourced, dated, region-specific data before any decision or claim.

## 1. Device comparison on a functional unit

Goal: choose between two monitoring devices for an internal design decision (not a public claim).

Functional unit: one year of continuous monitoring at one site (24 hours a day).

| Parameter | Device A | Device B |
|---|---|---|
| Average power | 8 W | 6 W |
| Service life | 5 years | 7 years |
| Embodied (manufacture) | 60 kg CO2e | 80 kg CO2e |
| Transport | 3 kg CO2e | 3 kg CO2e |
| End of life | 1 kg CO2e | 1 kg CO2e |

Use-phase energy over life:
- A: 8 W x 8760 h x 5 / 1000 = 350.4 kWh.
- B: 6 W x 8760 h x 7 / 1000 = 367.9 kWh.

Results at an illustrative grid intensity of 0.4 kg CO2e per kWh:

| | A | B |
|---|---|---|
| Operational | 140.2 kg | 147.2 kg |
| Life-cycle total | 204.2 kg | 231.2 kg |
| Per functional unit (per year) | 40.8 kg | 33.0 kg |

Interpretation:
- Comparing life-cycle totals would favour A, but A delivers only five functional units against B's seven. Per functional unit, B is about 19 % lower. Always normalise.
- Over a 5-year service requirement, B's equivalent is 5 x 33.0 = 165.1 kg, versus 204.2 kg for A, provided B's remaining life has value (reuse) - otherwise the boundary and allocation question must be stated explicitly.

Sensitivity to grid intensity (per year):

| Grid intensity (kg/kWh) | A | B |
|---|---|---|
| 0.1 | 19.8 | 17.3 |
| 0.4 | 40.8 | 33.0 |
| 0.7 | 61.9 | 48.8 |

- B is lower across the whole range here because both its power and its embodied impact per year of service (80 + 4 over 7 years = 12.0 versus 64 over 5 years = 12.8) are lower. Longer life is doing much of the work.
- Next checks: does B's 7-year life hold in the field (reliability data), is its embodied figure from comparable data, and does the result hold for other impact categories?

## 2. Software carbon intensity example

Simple case: a batch job uses E = 0.05 kWh, location-based grid intensity I = 400 g CO2e per kWh, embodied share M = 5 g CO2e, and processes R = 1000 requests.
- SCI = (0.05 x 400 + 5) / 1000 = 0.025 g CO2e per request.

Embodied amortisation for a shared server:
- Server embodied emissions 1500 kg CO2e, 4-year life (35 040 hours); the service uses 25 % of the server.
- Embodied share per hour = 1 500 000 g / 35 040 h x 0.25 = 10.7 g per hour.
- Server draw 200 W, service share 25 %, so 0.05 kWh per hour; operational 0.05 x 400 = 20 g per hour.
- At 20 000 requests per hour: (20 + 10.7) / 20 000 = 0.0015 g per request.
- On a 100 g per kWh grid: (5 + 10.7) / 20 000 = 0.00079 g per request - embodied now dominates, so longer hardware life and higher utilisation matter more than further efficiency.

Reduction levers:
- Energy: efficient algorithms, fewer wasted requests, right-sized instances, caching.
- Hardware: higher utilisation, longer life, fewer idle replicas.
- Carbon awareness: shift flexible work to lower-intensity times or regions, within latency, data residency and reliability constraints.

Offsets and renewable-energy certificates do not change the intensity score; report them separately.

## 3. Mapping engineering decisions to greenhouse-gas scopes

| Engineering decision | Scope affected (for the organisation making the product) |
|---|---|
| Fuel burned in on-site boilers, generators, company vehicles; process emissions; refrigerant leaks | Scope 1 |
| Electricity, heat or steam bought for factories, labs, offices, owned data centres | Scope 2 (report location-based and market-based) |
| Purchased materials, components and cloud services | Scope 3 upstream (purchased goods and services) |
| Shipping to customers by third parties | Scope 3 (transport and distribution) |
| Energy used by customers operating the product | Scope 3 downstream (use of sold products) |
| Disposal and recycling of sold products | Scope 3 downstream (end-of-life treatment) |

Note: one organisation's Scope 1 and 2 are another's Scope 3, so totals across a value chain must not be summed naively. Scope 3 has fifteen defined categories; state which are included.

Greenhouse gases are expressed in CO2e using global warming potentials with a stated time horizon (commonly 100 years) and assessment report version; mixing versions makes results inconsistent.

## 4. Allocation example

A process emits 1000 kg CO2e and produces two co-products: 800 kg of product X (market value 200) and 200 kg of product Y (market value 800).
- Mass allocation: X 800 kg CO2e, Y 200 kg CO2e.
- Economic allocation: X 200 kg CO2e, Y 800 kg CO2e.
The choice changes Y's footprint fourfold. Prefer avoiding allocation by subdividing the process or expanding the system; if allocation is necessary, justify the basis and show the sensitivity.

## 5. Data-quality checklist

- Source, publisher type, year, geography and technology match the case.
- Units and reference flows are consistent (per kg, per unit, per kWh).
- Primary data for the top contributors; secondary data documented.
- Factor time horizon and version are consistent across the study.
- Gaps and proxies are listed with their likely effect on conclusions.
- Calculations are scripted or in a reviewable workbook.

## 6. Eco-design checklist

Materials:
- Reduce mass and part count.
- Avoid restricted substances (confirm current lists with compliance).
- Prefer verified recycled or lower-impact materials with equivalent performance.
- Minimise material mixtures that cannot be separated.

Energy:
- Efficient conversion and low standby power.
- Power management and right-sized components.
- Efficient software and duty cycles.

Life extension:
- Durability margins, modular and replaceable wear parts and batteries.
- Standard fasteners, documented repair, spare parts availability and updateable firmware.

End of life:
- Design for disassembly, material marking and fewer adhesives.
- Plan take-back and recycling routes.

Packaging and logistics:
- Minimise packaging, use recyclable packaging and optimise volume.
- Prefer lower-impact transport modes where feasible.

Trade-offs to check:
- Safety, reliability, cost, performance, regulatory compliance and other environmental impact categories.

## 7. LCA phase prompts

1. Goal and scope: why, for whom, functional unit, boundary, cut-offs, allocation, impact categories and review needs.
2. Inventory: process flowchart, data collection, validation, relating data to the functional unit.
3. Impact assessment: category selection, characterisation, optional normalisation and weighting (weighting is value-based and not appropriate for public comparative claims).
4. Interpretation: significant issues, completeness, sensitivity and consistency checks, conclusions, limitations and recommendations.

Freshness: greenhouse-gas accounting standards and guidance, global warming potential values, grid intensities and restricted-substance lists are revised periodically; confirm current versions; last reviewed 2026-12.
