# Total cost of ownership

Implementation detail for the `procurement` skill: building a lifecycle cost comparison that is fair across options and transparent to approvers.

## 1. Cost elements checklist

| Phase | Elements to consider | Typical data source |
|---|---|---|
| Acquisition | Unit price, tooling, licences, freight and duty, installation, commissioning, training, internal project labour | Bids, logistics quotes, project plan |
| Operation | Energy and consumables, operator labour, software subscriptions, space, insurance | Data sheets, metered usage of similar assets, tariffs |
| Maintenance | Planned maintenance, spares, service contracts, calibration, inspections | Supplier maintenance schedule, maintenance history |
| Quality and downtime | Scrap, rework, expected downtime hours x cost per hour, expediting | Failure rates, line contribution margin |
| Risk and compliance | Certification, audits, supply-disruption allowance, price escalation | Risk register, index forecasts |
| Financing | Payment terms, leasing cost, cost of capital | Treasury |
| End of life | Decommissioning, data destruction, disposal or recycling fees, residual or resale value | Market resale data, disposal quotes |

Rules:
- Same horizon for all options (the shorter useful life, or replacement cycles to a common horizon, or compare equivalent annual cost).
- Same discount rate (use the organisation's hurdle rate or cost of capital set by finance).
- Same volume and duty-cycle assumptions.
- Exclude sunk costs and costs identical across options.
- Separate cash costs from risk allowances so approvers can see both.

## 2. Discounted TCO formula

```text
PV = C0 + sum_{t=1..N} A_t / (1 + r)^t  -  R_N / (1 + r)^N
EAC = PV / AF,  where AF = sum_{t=1..N} 1 / (1 + r)^t
```

C0 = up-front cost at time zero, A_t = net annual cost in year t, R_N = residual value net of disposal cost at year N (negative if disposal is a net cost), r = discount rate, EAC = equivalent annual cost.

## 3. Worked example: two production machines, 5 years, r = 8 percent

| Item | Option X | Option Y |
|---|---|---|
| Purchase price | 250,000 | 205,000 |
| Installation | 20,000 | 25,000 |
| Energy per year | 30,000 | 38,000 |
| Maintenance per year | 12,000 | 16,000 |
| Expected downtime cost per year | 8,000 | 14,000 |
| Net residual at year 5 | +10,000 (resale) | -5,000 (disposal cost) |

Annuity factor at 8 percent for 5 years = 3.9927.

```text
PV(X) = 270,000 + 50,000 x 3.9927 - 10,000 / 1.08^5 = about 462,830
PV(Y) = 230,000 + 68,000 x 3.9927 + 5,000 / 1.08^5 = about 504,907
EAC(X) = 462,830 / 3.9927 = about 115,919 per year
EAC(Y) = 504,907 / 3.9927 = about 126,457 per year
```

Undiscounted totals are 510,000 for X and 575,000 for Y. X costs 45,000 more to buy but about 42,000 less in present-value terms over the horizon.

Sensitivity to run before recommending X:
- Energy price minus 30 percent: X's advantage narrows because X saves on energy; recompute.
- Downtime cost: if the line's contribution margin per hour is uncertain, show a low and high case.
- Horizon of 3 years instead of 5: the up-front premium of X has less time to pay back.
- Break-even: find the annual saving at which present values are equal; compare it with the confidence in the operating estimates.

## 4. Should-cost build-up

Use for single-source justification, negotiation preparation or price reasonableness.

| Component | How to estimate |
|---|---|
| Material | Bill of materials quantity x current index or market price, plus scrap allowance |
| Conversion | Cycle time x machine and labour rate in the supplier's region |
| Overhead | Percentage of conversion cost typical for the process |
| Logistics | Freight per unit for the agreed delivery term |
| Margin | Range observed for the industry from public filings or benchmarks |

A bid more than about 15 to 20 percent above should-cost warrants a cost-breakdown request; one far below should-cost warrants a capability and sustainability check (possible quality shortcuts, labour abuse or a loss-leader followed by price rises). These bands are rules of thumb; calibrate to the category.

## 5. Price adjustment and indexation

For long contracts with volatile inputs, link the price component to a published index instead of building risk premiums into a fixed price:

```text
P_new = P_base x (a + b x I_mat_new / I_mat_base + c x I_lab_new / I_lab_base),  a + b + c = 1
```

a is the fixed share, b and c the material and labour shares from the cost breakdown. Specify the index series, base month, review frequency, caps or collars and rounding rules in the contract.

## 6. Presenting TCO to approvers

- One table of assumptions with owner, source and date.
- PV and EAC per option, with undiscounted totals for intuition.
- The two or three assumptions that could flip the ranking, with break-even values.
- Non-quantified factors (strategic fit, supplier risk, sustainability) listed separately rather than forced into money.
- A statement of what was not included and why.

## 7. Common errors

- Comparing a 5-year cost of one option with a 7-year cost of another.
- Double counting: including both depreciation and purchase price.
- Using list energy prices for one option and contracted prices for another.
- Treating supplier-quoted maintenance as certain when history shows overruns.
- Ignoring disposal cost for items with hazardous materials or data-bearing components.
