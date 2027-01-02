# Valuation, diligence and integration toolkit

Working detail for the `corporate-development` skill. All figures are illustrative (currency units in millions) and were recomputed with the script in section 7. They are teaching examples, not valuation opinions.

## 1. Discounted cash flow (income approach)

Inputs: unlevered free cash flow forecast years 1-5 of 12.0, 13.5, 15.0, 16.2, 17.0; WACC 10%; long-term growth 2.5%; end-of-year discounting.

| Step | Result |
|---|---|
| PV of forecast cash flows | 54.96 |
| Terminal value at year 5 = 17.0 x 1.025 / (0.10 - 0.025) | 232.33 |
| PV of terminal value (/ 1.10^5) | 144.26 |
| Enterprise value | 199.22 |
| Terminal value share of EV | 72.4% |

Sensitivity of enterprise value:

| WACC \ g | 2.0% | 3.0% |
|---|---|---|
| 9% | 217.5 | 246.2 |
| 11% | 167.8 | 183.4 |

Reading: in this example a one-point change in WACC moves value by about 12-16% (+16% at 9%, -12% at 11%, holding g at 2.5%); present the range and say which assumptions drive it. Checks: growth below long-run nominal economy growth; WACC in the same currency and inflation basis as cash flows; terminal-year capex and working capital consistent with growth; a mid-year convention, if used, applied consistently.

## 2. Equity bridge

| Item | Amount |
|---|---|
| Enterprise value | 199.22 |
| Less net financial debt | (40.00) |
| **Equity value** | **159.22** |

In a real case also consider debt-like items found in diligence: underfunded pensions, lease liabilities (consistent with whether EBITDA or cash flows are pre- or post-lease), deferred and contingent consideration, overdue payables, tax exposures, customer prepayments, non-controlling interests; and add non-operating assets such as surplus cash or investments. Normalised working capital is agreed separately and drives a price adjustment.

## 3. Market approach cross-check

1. Choose comparables by business model, growth, margin, size and geography; document exclusions.
2. Use consistent metric definitions (calendarised, pre- or post-lease, adjusted for one-offs).
3. Look at the distribution (median and interquartile range), not just the mean.
4. Precedent transactions include control premiums and market-cycle effects; note dates.
5. Explain why the selected multiple differs from the median (growth, margin, risk).

## 4. Synergy net present value

Assumptions: run-rate pre-tax cost synergies 10.0 per year; achievement 25%, 75%, 100% in years 1-3; one-off integration costs 8.0 (year 1) and 4.0 (year 2); tax 25%; discount rate 10%; full run-rate held flat in perpetuity from year 4.

| Year | Synergy | One-off cost | Pre-tax net | After tax |
|---|---|---|---|---|
| 1 | 2.5 | (8.0) | (5.5) | (4.125) |
| 2 | 7.5 | (4.0) | 3.5 | 2.625 |
| 3 | 10.0 | 0 | 10.0 | 7.5 |

Perpetuity at year 3 = 7.5 / 0.10 = 75.0. NPV = 60.4. Apply a probability or haircut per lever (for example 90% procurement, 70% footprint, 30% revenue) and show the committed case separately. Common errors: counting synergies already in the target's standalone plan; ignoring dis-synergies (customer loss, retention bonuses); forgetting tax or the time to realise.

## 5. Accretion / dilution screen

Acquirer net income 100 on 50 shares (EPS 2.00). Target net income 12. Price 150, paid half in new shares at 20 (3.75 shares) and half in new debt at 6% interest. Pre-tax synergies 5. Tax 25%.

| Line | Amount |
|---|---|
| Acquirer + target net income | 112.0 |
| After-tax interest on 75 debt (75 x 6% x 0.75) | (3.375) |
| After-tax synergies (5 x 0.75) | 3.75 |
| Pro forma net income | 112.375 |
| Pro forma shares | 53.75 |
| Pro forma EPS | 2.0907 (+4.5% accretive) |

Also show amortisation of acquired intangibles from purchase accounting (which can turn accretion into dilution), transaction costs, and returns: an accretive deal can still earn below the cost of capital.

## 6. Purchase accounting illustration

Consideration 150; acquisition-date fair value of identifiable net assets 95 (after recognising intangibles such as customer relationships and technology, and deferred tax on the fair-value step-ups). Goodwill = 150 - 95 = 55. If net assets exceeded consideration, the acquirer reassesses identification and measurement before recognising any gain on a bargain purchase in profit or loss. Measurement-period adjustments, contingent consideration and transaction costs (expensed) need finance and auditor review.

## 7. Verification script

```python
fcf=[12,13.5,15,16.2,17]
def ev(w,g):
    pv=sum(c/(1+w)**(i+1) for i,c in enumerate(fcf))
    tv=fcf[-1]*(1+g)/(w-g)
    return pv,tv,tv/(1+w)**5,pv+tv/(1+w)**5
pv,tv,pvtv,e=ev(0.10,0.025)
print(round(pv,2),round(tv,2),round(pvtv,2),round(e,2),round(pvtv/e*100,1))
print([round(ev(w,g)[3],1) for w in (0.09,0.11) for g in (0.02,0.03)])
cf=[(10*p-c)*0.75 for p,c in ((0.25,8),(0.75,4),(1,0))]
npv=sum(c/1.1**(i+1) for i,c in enumerate(cf))+cf[-1]/0.1/1.1**3
print([round(c,3) for c in cf],round(npv,1))
eps=(100+12-75*0.06*0.75+5*0.75)/(50+75/20)
print(round(eps,4),round((eps/2-1)*100,2))
```

Expected output: `54.96 232.33 144.26 199.22 72.4`, `[217.5, 246.2, 167.8, 183.4]`, `[-4.125, 2.625, 7.5] 60.4`, `2.0907 4.53`.

## 8. Due diligence request checklist (risk-based; scale to deal)

- **Commercial**: market size and growth evidence, customer concentration and cohort retention, pricing power, pipeline quality, competitor positioning.
- **Financial**: quality of earnings (one-offs, revenue recognition, capitalised costs), normalised working capital, net debt and debt-like items, cash conversion, forecast track record.
- **Tax**: exposures, losses and their usability, transfer pricing, indirect tax.
- **Legal**: corporate structure, change-of-control clauses, material contracts, litigation, intellectual property ownership, licences.
- **Regulatory and compliance**: permits, sanctions and export controls, anti-bribery, sector regulation.
- **People**: key-person dependency, retention, compensation and pension obligations, labour relations, culture.
- **Technology, cyber and data**: architecture, technical debt, security incidents, data protection compliance, open-source licence use.
- **Operations and ESG**: supply chain, capacity, environmental liabilities, health and safety.

Each finding: description, evidence, severity (deal-breaker, price, protection, integration, note), proposed treatment, owner.

## 9. Clean-team and pre-closing conduct rules

- Before clearance each party continues to operate independently; no joint pricing, customer allocation, or buyer control over the target's ordinary-course decisions beyond agreed covenants.
- Competitively sensitive information (current and future prices, margins by customer, bids, capacity plans, salaries) goes only to a named clean team, under a written protocol, aggregated or redacted where possible; outputs reviewed by counsel before release to business teams.
- Integration planning is allowed, implementation is not.
- Filing analysis by jurisdiction covers turnover or asset thresholds, foreign-investment screening, waiting periods and possible remedies. Thresholds and timelines are jurisdiction-specific and change; confirm locally with counsel.

## 10. Investment committee paper outline

1. Decision requested and recommendation.
2. Strategic rationale and alternatives considered (build, partner, buy, do nothing).
3. Target overview and diligence summary with red flags.
4. Valuation range (by approach), price, walk-away value, sensitivities.
5. Synergies (committed vs upside), integration costs, returns vs hurdle, accretion/dilution, financing and leverage.
6. Key risks, mitigations and residual risk accepted.
7. Regulatory path and timetable.
8. Integration plan, leadership and value-capture governance.
9. Dissenting views and open items.

## 11. Synergy tracker fields

Lever, owner, baseline, target run-rate, phasing, one-off cost budget and actual, status (identified, planned, in execution, realised), evidence of realisation (ledger reference), risk rating, variance explanation. Reconcile realised synergies to the financial ledger, not to self-reported estimates.
