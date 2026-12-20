# GHG inventory and metric definitions

Operational guide to building a corporate greenhouse gas inventory and defining sustainability metrics that can be reproduced and assured. Factor values below are placeholders; always use current published factors for the correct year, geography and activity and record their edition.

## 1. Inventory basis document

Record before calculating:
- Reporting period and base year, and why the base year was chosen.
- Consolidation approach: equity share, financial control or operational control; list of entities and ownership.
- Gases covered: carbon dioxide, methane, nitrous oxide, hydrofluorocarbons, perfluorocarbons, sulphur hexafluoride and nitrogen trifluoride; state if any are not applicable.
- Global warming potential set (assessment report and time horizon, normally 100-year).
- Significance threshold for base-year recalculation (commonly expressed as a percentage of base-year emissions; set and justify your own).
- Materiality and de minimis exclusion policy.
- Scope 2 method: both location-based and market-based.
- Treatment of biogenic carbon (reported separately from scopes).

## 2. Source identification

| Scope | Typical sources | Activity data |
|---|---|---|
| 1 Stationary combustion | Boilers, generators, furnaces | Fuel volumes from invoices or meters |
| 1 Mobile combustion | Owned or controlled vehicles | Fuel cards or litres; distance as fallback |
| 1 Process | Chemical or physical transformation | Production volumes and process factors |
| 1 Fugitive | Refrigerant leaks, fire suppression | Top-up quantities from service records (mass-balance) |
| 2 | Purchased electricity, heat, steam, cooling | kWh or GJ from invoices or meters |
| 3 | Value chain (see section 4) | Spend, mass, distance, supplier data |

Leased assets: classify by the consolidation approach and lease type; be consistent year to year.

## 3. Scope 2 dual reporting

- **Location-based**: kWh x average grid emission factor for the location and period.
- **Market-based**: kWh covered by contractual instruments x the instrument's factor (renewable certificates or supplier-specific rates, often zero for renewables), plus uncovered kWh x residual-mix factor (or grid average where no residual mix exists, disclosed).
- Contractual instruments must meet quality criteria: convey the attribute claim, be retired or cancelled on behalf of the reporter, match the reporting period reasonably closely, and come from the same market as consumption.

Freshness: scope 2 accounting rules are under revision; check the current guidance before each cycle; last reviewed 2026-12.

## 4. Scope 3 categories

Upstream:
1. Purchased goods and services
2. Capital goods
3. Fuel- and energy-related activities not in scope 1 or 2 (upstream fuel emissions, transmission and distribution losses)
4. Upstream transportation and distribution
5. Waste generated in operations
6. Business travel
7. Employee commuting (optionally home working)
8. Upstream leased assets

Downstream:
9. Downstream transportation and distribution
10. Processing of sold products
11. Use of sold products
12. End-of-life treatment of sold products
13. Downstream leased assets
14. Franchises
15. Investments

Screening method: estimate each category with the simplest available data (spend x environmentally extended input-output factors, or averages), then rank. Report categories that are large, where the organization has influence, that drive risk, that stakeholders expect, or that are in targets. Justify exclusions in writing.

Calculation methods per category, from most to least specific: supplier-specific (cradle-to-gate product footprints or allocated supplier inventories), hybrid (supplier scope 1 and 2 plus averages for upstream), average-data (mass or units x factor), spend-based (spend x factor, inflation-adjusted to the factor's base year and currency).

Double counting check: the same emission must not appear in two categories or scopes within one inventory (for example, fuel in owned vehicles in scope 1 and in business travel).

## 5. Calculation and factor register

Core formula: emissions (tCO2e) = activity data x emission factor x GWP, summed over gases (or using a combined CO2e factor), with unit conversions recorded.

Factor register fields: factor ID, activity, unit, gas or CO2e, value, source and edition, geography, year, date accessed, applied from/to, reviewer.

Worked example (placeholder factors):

| Source | Activity | Factor | tCO2e |
|---|---|---|---|
| Diesel generators (scope 1) | 10,000 L | 2.69 kgCO2e/L | 26.9 |
| Refrigerant top-up R-410A (scope 1) | 5 kg | GWP about 2,088 (blend; use your GWP set) | 10.4 |
| Electricity location-based (scope 2) | 500 MWh | 0.40 tCO2e/MWh | 200.0 |
| Electricity market-based (scope 2) | 300 MWh certificates at 0; 200 MWh residual at 0.55 | | 110.0 |
| Purchased goods spend (scope 3 cat. 1) | 2.0 M currency units | 0.35 kgCO2e per unit | 700.0 |

Totals: scope 1 = 37.3; scope 2 location = 200.0, market = 110.0; scope 3 cat. 1 = 700.0 tCO2e. Report scope 2 under each method; do not add both methods together.

## 6. Uncertainty and data quality

- Classify each data line: measured, calculated from primary data, estimated, extrapolated, proxy.
- Disclose the share of each scope based on estimates.
- Qualitative data-quality scoring per scope 3 category (technology, time, geography representativeness, completeness, reliability) helps prioritize improvement.
- Quantitative uncertainty (for example combining relative uncertainties in quadrature for multiplied quantities) is useful for major sources; document assumptions.

## 7. Base-year recalculation

Recalculate base year (and intermediate years where needed) when cumulative changes exceed the significance threshold due to:
- Structural changes: acquisitions, divestments, mergers, outsourcing or insourcing of emitting activities.
- Changes in calculation methodology or factors that significantly change results.
- Discovery of significant errors.

Do not recalculate for organic growth or decline. Record the trigger, the calculation and the restated figures, and disclose them.

## 8. Intensity and other metric definitions

Intensity metrics = emissions / normalizing factor (revenue, production unit, floor area, FTE). Disclose numerator scope coverage and the denominator definition, and report absolute figures alongside; intensity can fall while absolute emissions rise.

Metric definition template:

| Field | Content |
|---|---|
| Name and code | |
| Purpose and material topic | |
| Unit | |
| Formula | Including unit conversions |
| Boundary | Entities, sites, value chain stages |
| Data sources and systems | |
| Estimation rules | When and how gaps are filled; flagging |
| Controls | Reconciliations, reviews, approvals |
| Owner and reviewer | |
| Frequency and cut-off | |
| Restatement policy | |

Common social metrics to define with equal rigour: lost-time injury frequency rate (injuries x a standard hours base / hours worked; state the base), employee turnover rate (leavers / average headcount), gender pay gap (difference in mean or median hourly pay as a percentage of the higher group; state which).

## 9. Targets, reductions and credits

- Express targets with base year, target year, scopes and categories covered, absolute or intensity form, and the share of emissions covered.
- Track progress from inventory data, not from planned actions.
- Carbon credits: report separately, with project type, avoidance or removal, vintage, verification standard, registry and retirement serial numbers; do not deduct from scope totals.
- Removals within the value chain need specific accounting rules; check current guidance before reporting them.

## 10. Claim substantiation checks

Before any public environmental claim:
1. Is the claim specific (what, which scope, which product, which period)?
2. Is it backed by an inventory or life-cycle assessment covering the claim's boundary?
3. Does it rely on credits? If so, is that stated clearly and close to the claim?
4. Is any comparison like-for-like and based on the same method?
5. Does it omit material information (for example "renewable office" while scope 3 dominates)?
6. Is it allowed in the target jurisdictions (some restrict claims based on offsets or generic terms; jurisdiction-specific; confirm locally)?
7. Has legal and communications approval been recorded?

## 11. Controls before publication

- Reviewer reproduces totals from the workbook.
- Year-on-year variance analysis with explanations above a set threshold.
- Factor register checked for edition and geography.
- Scope 2 instruments reconciled to registry retirements.
- Restatements disclosed with reasons.
