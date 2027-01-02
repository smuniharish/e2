---
name: sustainability-engineering
description: Reduce the environmental impact of products, systems and software through engineering decisions - life-cycle assessment framing (goal, functional unit, system boundary, inventory, impact assessment, interpretation), greenhouse-gas scope accounting for engineering choices, eco-design (materials, energy efficiency, durability, repairability, end of life), software carbon intensity and carbon-aware operation - with honest uncertainty and no unsupported green claims. Use when comparing design options on environmental impact, estimating product or service footprints, setting energy or carbon budgets, designing for circularity, or reviewing sustainability claims made about engineering work.
---

# Sustainability Engineering

## Purpose
Help engineering teams make design, operational and sourcing choices that lower environmental impact across the whole life cycle, using defensible numbers. The skill frames comparisons around a functional unit and a clear boundary, accounts for manufacturing, use and end-of-life stages, applies energy and carbon metrics to hardware and software, and avoids claims the evidence cannot support.

## When to use
- Comparing materials, components, architectures, suppliers or hosting options on environmental impact.
- Estimating the footprint of a product, device, facility, process or software service.
- Setting energy, carbon or material budgets and tracking them as technical performance measures.
- Designing for durability, repair, reuse, recycling or reduced hazardous substances.
- Reviewing or drafting sustainability statements about engineering work.

## Scope and non-goals
- Covers engineering-level life-cycle thinking, footprint estimation, eco-design, energy efficiency and software carbon intensity.
- Corporate ESG strategy, disclosures and reporting assurance belong to `sustainability-esg`; cloud spend to `cloud-cost-optimization`; performance tuning to `performance-engineering`; supplier selection to `procurement`.
- Out of scope: certifying environmental product declarations, issuing public comparative claims without independent critical review, or giving legal advice on environmental regulation.

## Required inputs and context
- Purpose of the study and audience (internal design decision, customer request, public claim).
- Function delivered and service life; usage profile (hours, load, utilisation); location of use and manufacture.
- Bill of materials, masses, processes, energy use per stage, transport, packaging and end-of-life routes.
- Emission factors and datasets with their source year, region and method; grid intensity data (average and, where justified, marginal).
- Regulatory constraints (restricted substances, energy labelling, take-back obligations) to be confirmed with qualified specialists.

## Key concepts
- **Life-cycle assessment (LCA) phases**: goal and scope definition; life-cycle inventory (inputs and outputs per process); impact assessment (translating inventory into impact categories such as climate change, acidification, water use, resource depletion); interpretation (significance, sensitivity, completeness, conclusions and limitations). The phases iterate.
- **Functional unit**: the quantified function being compared (for example "one year of display use at 8 hours per day" or "1000 API requests served"); all flows are normalised to it. Comparisons without a common functional unit are invalid.
- **System boundary**: which life-cycle stages and processes are included (cradle-to-gate, cradle-to-grave, gate-to-gate); cut-off criteria must be stated.
- **Allocation**: how impacts are split among co-products or shared infrastructure (by physical relationship, mass, energy or economic value); avoid it where possible by subdividing processes; test sensitivity to the choice.
- **Greenhouse-gas scopes**: Scope 1 direct emissions from owned sources; Scope 2 indirect from purchased electricity, heat and steam (report both location-based and market-based figures); Scope 3 other value-chain emissions in upstream and downstream categories (purchased goods, use of sold products, end of life and others).
- **CO2e and global warming potential**: gases converted to carbon-dioxide equivalents with a stated time horizon and assessment report version.
- **Embodied vs operational impact**: manufacture and transport versus use-phase energy; their ratio depends strongly on grid intensity and service life.
- **Software carbon intensity**: rate of emissions per functional unit, (E x I + M) per R, where E is energy, I is location-based grid intensity, M is the share of embodied emissions of the hardware used, and R is the functional unit. Reduce it through energy efficiency, hardware efficiency and carbon awareness, not through offsets.
- **Eco-design levers**: dematerialise, choose lower-impact and recycled materials, improve efficiency, extend life (durability, modularity, repairability, upgradability), design for disassembly and recycling, and reduce hazardous substances.
- **Rebound effects**: efficiency gains can raise total use; consider system-level outcomes.

## Workflow
1. **Set the goal and audience.** Internal decision, customer data request or public claim; public comparative claims need stricter method and independent review.
2. **Define the functional unit and reference flows.** State function, performance level, duration and how much product is needed per unit.
3. **Draw the boundary.** List included stages and processes, cut-offs, time period and geography; justify exclusions.
4. **Collect inventory data.** Primary data for the main contributors (materials, energy, manufacturing, use); secondary datasets for the rest; record source, year, region and quality.
5. **Calculate impacts.** Apply emission and characterisation factors; keep calculations in a reviewable workbook or script.
6. **Find hotspots.** Rank stages and components by contribution; focus effort where most impact sits.
7. **Run sensitivity and uncertainty checks.** Vary grid intensity, lifetime, usage, allocation choices and data gaps; check whether conclusions change.
8. **Generate eco-design options.** Address the hotspots with design, material, efficiency, life-extension and end-of-life options; check trade-offs with cost, performance, safety and reliability.
9. **Compare options on the same functional unit.** Present ranges, not only point values, and say when differences are within uncertainty.
10. **Set budgets and monitor.** Turn targets into measurable budgets (energy per unit, carbon per request, mass of virgin material) and track them in operation.
11. **Communicate honestly.** State scope, assumptions, data quality, limitations and whether results are reviewed; avoid unsupported absolute claims ("carbon neutral", "green").
12. **Hand over and review.** Assign owners for data updates, monitoring and periodic review.

## Decision guidance
| Situation | Guidance |
|---|---|
| Screening vs detailed study | Screening (spend-based or simplified) to find hotspots early; detailed process-based study for decisions with high stakes or public claims |
| Embodied vs operational focus | Low-carbon grid or short use: embodied impact usually dominates, so extend life and reduce material; carbon-intensive grid or long high-load use: efficiency dominates |
| Replace vs keep equipment | Compare total life-cycle impact per functional unit including the new device's embodied impact; early replacement often loses unless efficiency gains are large |
| Average vs marginal grid factors | Average (location-based) for accounting; marginal for estimating the effect of a change in load or timing; label which is used |
| Recycled vs virgin material | Check equivalent performance, recycled content verification and allocation method |
| Offsets | Report separately from reductions; do not use them to claim reduced intensity |

- If conclusions flip within plausible parameter ranges, report "inconclusive" and the condition that decides.
- Burden shifting is a failure: reducing carbon by raising toxicity, water use or safety risk needs explicit discussion.
- Public comparative claims need independent review and legal or compliance input.

## Core practices
- **Must:** Frame life-cycle studies with a stated goal, functional unit and system boundary; carry inventory through impact assessment to interpretation with sensitivity checks; and require independent critical review before comparative claims are made public.
- **Must:** Account for greenhouse gases by scope - direct, purchased energy and value chain - reporting purchased electricity on both location and market bases with documented emission factors.
- **Must:** Measure carbon intensity per functional unit (energy times grid intensity plus embodied emissions, divided by the unit) and reduce it through efficiency and carbon awareness, not offsets.
- **Should:** Apply energy efficiency, hardware efficiency and carbon awareness to reduce the emissions of software systems.

## Implementation patterns
- Use-phase energy (kWh) = power (W) x hours per year x years / 1000.
- Operational emissions = energy x grid intensity; total = embodied + transport + operational + end of life.
- Per functional unit = total / number of functional units delivered.
- SCI = (E x I + M) / R.

Comparison helper (standard Python):
```python
def footprint(watts, years, grid_kg_per_kwh, embodied, transport=0.0, eol=0.0):
    kwh = watts * 24 * 365 * years / 1000
    total = embodied + transport + eol + kwh * grid_kg_per_kwh
    return total, total / years

for grid in (0.1, 0.4, 0.7):
    a = footprint(8, 5, grid, 60, 3, 1)[1]
    b = footprint(6, 7, grid, 80, 3, 1)[1]
    print(grid, round(a, 2), round(b, 2))
```
Continuous operation (24 hours a day) is assumed in the helper; adjust to the real usage profile.

## Verification and acceptance
- Functional unit, boundary, cut-offs and allocation rules are stated and applied consistently to all options.
- Every factor and dataset has source, year, region and version recorded in the evidence file, not hidden in formulas.
- Calculations are reproducible from the inventory and factors.
- Hotspot, sensitivity and uncertainty results are shown; conclusions note whether they are robust.
- Scope 2 is reported on both bases where relevant; Scope 3 categories included or excluded are stated with reasons.
- Trade-offs with safety, reliability, cost and other impact categories are discussed.
- Claims match the evidence and review level.

## Common failure modes
- **Different functional units** -> unfair comparisons -> normalise all options to one functional unit.
- **Use phase only** -> missing embodied impacts -> include manufacture, transport and end of life.
- **Single grid factor without sensitivity** -> conclusions that flip by region -> test a range of intensities.
- **Offsets presented as reductions** -> misleading claims -> report separately.
- **Outdated or mismatched emission factors** -> wrong totals -> record factor source and year and refresh.
- **Burden shifting** -> lower carbon, higher other harm -> check other impact categories.
- **Ignoring rebound** -> efficiency raises total use -> evaluate system-level outcomes.
- **Unreviewed public claims** -> legal and reputational exposure -> independent review and compliance input.

## Troubleshooting
- Totals dominated by one unexpected item: check units (g vs kg, kWh vs MWh), mass and factor mapping.
- Results differ from a supplier's figure: compare boundaries, functional units, factor sets and allocation.
- Software estimates unstable: separate measurement of energy, choose a stable functional unit, and use consistent time windows.

## Escalation and limitations
- Regulatory compliance (restricted substances, take-back, energy labelling, disclosure rules) needs qualified compliance and legal review.
- Public environmental claims and product declarations need independent verification and approval by accountable owners.
- Escalate data gaps that could change a decision, and any safety or reliability compromise proposed for environmental gain.
- This skill does not certify footprints, declarations or compliance.
- If a shared or published figure is later found wrong (unit error, superseded factor, boundary change), stop further use, recompute with the corrected inputs, record the change and its cause, and notify the owner of every document or claim that used it so they can decide on correction or withdrawal; do not silently overwrite the old figure.
- Supplier primary data is often commercially confidential; keep it in access-controlled workbooks and publish only aggregated results agreed with the supplier.
- Software carbon intensity follows the Green Software Foundation specification (also published as ISO/IEC 21031:2024); term definitions can change between versions, so record the version applied.

## Expected output
Goal and scope statement; functional unit and boundary diagram; inventory with data sources; impact results by stage and component; hotspot, sensitivity and uncertainty analysis; eco-design options with trade-offs; budgets and monitoring plan; claim wording reviewed against evidence.

## Related skills
- `sustainability-esg` - corporate strategy, disclosure and reporting.
- `cloud-cost-optimization` - cloud efficiency that often lowers energy use.
- `performance-engineering` - efficiency of software and systems.
- `procurement` - supplier data and sustainable sourcing.
- `mechanical-engineering` - material selection and durability.
- `manufacturing-engineering` - process energy, scrap and yield.
- `systems-engineering` - budgets and technical performance measures.

## Reference files
- [LCA, greenhouse-gas scopes and eco-design](references/lca-ghg-ecodesign.md) - worked device comparison per functional unit with grid sensitivity, software carbon intensity example, scope mapping for engineering decisions, allocation example, data-quality checklist and eco-design checklist.

## Agent conduct and safety
- Never present an AI-generated footprint or assessment as verified, certified or independently reviewed.
- Do not trade away safety, reliability or regulatory compliance for environmental gains without qualified review.
- State assumptions, units, functional unit, boundaries, factor sources and uncertainty.
- Distinguish screening estimates, detailed assessments, verified declarations and marketing claims.
- Escalate unsupported claims, data gaps and compliance questions to accountable specialists.

## Completion checklist
- [ ] Goal, audience, functional unit and boundary are stated.
- [ ] Inventory and factors are sourced, dated and reproducible.
- [ ] Embodied, operational and end-of-life stages are covered or exclusions justified.
- [ ] Sensitivity to grid intensity, lifetime and allocation is shown.
- [ ] Options are compared on the same functional unit with trade-offs discussed.
- [ ] Claims match evidence and review level; escalations are listed.
