# Opportunity scoring and business case

## 1. Weighted opportunity scorecard

Score each criterion 1 to 5 using the anchors; weights sum to 100. Calibrate weights with the sponsor before scoring any opportunity, so the scorecard is not tuned to a favourite.

| Criterion | Weight | 1 (weak) | 3 (moderate) | 5 (strong) |
|---|---|---|---|---|
| Customer problem severity | 20 | Nice to have | Recognised cost | Urgent, quantified, budgeted |
| Thesis and strategic fit | 15 | Off-thesis | Adjacent | Core to thesis |
| Revenue potential (3-year) | 15 | Below minimum viable size | Meets minimum | Several times minimum |
| Right to win | 15 | No differentiation | Parity | Clear, defensible advantage |
| Capability readiness | 10 | Major build needed | Minor gaps | Ready now |
| Time to first revenue | 10 | More than 24 months | 12 to 24 months | Under 12 months |
| Risk (legal, reputational, delivery), inverted | 15 | High, hard to mitigate | Moderate, mitigable | Low |

Weighted score = sum(weight x score) / 5, giving 20 to 100. Example cut-offs: below 50 stop; 50 to 69 park and revisit when evidence changes; 70 or more qualify and assign an owner. Treat cut-offs as policy choices, not truths.

Example (illustrative): problem 4, fit 5, revenue 3, right to win 4, capability 3, time 3, risk 4.
Weighted = (20x4 + 15x5 + 15x3 + 15x4 + 10x3 + 10x3 + 15x4) / 5 = (80 + 75 + 45 + 60 + 30 + 30 + 60) / 5 = 380 / 5 = 76 -> qualify.

Record the evidence for every score. Two scorers working independently and then reconciling reduces individual bias.

## 2. Scenario-weighted business case

Model at least three scenarios with explicit assumptions and probabilities. Show the expected value and the worst case side by side; a positive expected value does not justify an initiative whose downside the organisation cannot absorb.

Illustrative inputs (replace with your own): an up-front investment of 250,000 in year 0, then net cash flows for years 1 to 3; discount rate 12 percent (use the approved rate).

| Scenario | Probability | Y0 | Y1 | Y2 | Y3 | NPV at 12% |
|---|---|---|---|---|---|---|
| Low | 0.3 | -250,000 | 40,000 | 90,000 | 120,000 | about -57,100 |
| Base | 0.5 | -250,000 | 120,000 | 220,000 | 300,000 | about 246,100 |
| High | 0.2 | -250,000 | 200,000 | 400,000 | 550,000 | about 638,900 |

Expected NPV = 0.3 x (-57,125) + 0.5 x 246,060 + 0.2 x 638,928 = about 233,700.

```python
def npv(rate, cashflows):
    return sum(cf / (1 + rate) ** t for t, cf in enumerate(cashflows))

scenarios = {
    "low":  (0.3, [-250_000,  40_000,  90_000, 120_000]),
    "base": (0.5, [-250_000, 120_000, 220_000, 300_000]),
    "high": (0.2, [-250_000, 200_000, 400_000, 550_000]),
}
assert abs(sum(p for p, _ in scenarios.values()) - 1) < 1e-9
expected = sum(p * npv(0.12, cf) for p, cf in scenarios.values())
print(round(expected))  # 233678
```

Interpretation: the expected NPV is positive, but the low scenario loses about 57,000 in present-value terms. Decide whether that exposure is acceptable, and structure the effort to learn cheaply first (for example a paid pilot that reveals which scenario is unfolding before the full investment).

Assumption register for each scenario: market adoption, price, sales cycle length, partner contribution, cost-to-serve, ramp time of people, churn. Mark each as fact (with source), estimate (with method) or assumption (with owner to validate).

Sensitivity: vary the two or three most uncertain assumptions one at a time and report which ones flip the decision. Those are the assumptions the pilot must test.

## 3. Pilot charter

| Section | Content |
|---|---|
| Hypothesis | What the pilot will prove or disprove, linked to the business case assumption |
| Counterparty and sponsor | Named organisation and accountable person on each side |
| Scope | Customers, products, geography, duration |
| Success metrics | Measures, thresholds and data source, agreed in writing |
| Kill criteria | Results that end the pilot early |
| Commercials | Who pays what; pricing during and after the pilot |
| Data and IP | What data is shared, under which agreement; ownership of jointly created work |
| Resources | People and time from each side |
| Exit and transition | What happens to customers, data and materials if the pilot stops |
| Decision | Date and forum for the scale, change or stop decision |

## 4. Stage-gate review template

| Gate | Entry criteria | Evidence presented | Decision | Conditions | Next review |
|---|---|---|---|---|---|
| Qualify | Score at or above cut-off; sponsor named | Scorecard with evidence | Go, hold or stop | | |
| Validate | Costly customer evidence (LOI, paid pilot, pre-order) | Evidence ladder entries | | | |
| Pilot | Charter signed; due diligence complete | Charter, screening results | | | |
| Scale | Pilot criteria met; base case positive; downside acceptable | Pilot readout, updated case | | | |

Every stop decision records the reason and what evidence would reopen it.

## 5. Counterparty due-diligence checklist (proportionate to risk)

- [ ] Legal identity, ownership and beneficial owners confirmed.
- [ ] Sanctions and restricted-party screening completed and recorded with date.
- [ ] Financial health reviewed for the size of commitment.
- [ ] Anti-bribery red flags reviewed: government ownership or officials involved, requests for unusual payments or cash, success fees without clear services, intermediaries recommended by an official, resistance to anti-bribery clauses.
- [ ] Reputation and litigation search.
- [ ] Security and data-protection posture if data will be shared.
- [ ] Human-rights, labour and environmental risks where operations or supply chains are involved.
- [ ] Conflicts of interest declared by our people.

## 6. Competition-law guardrails for growth discussions (jurisdiction-specific; confirm locally)

- Before meeting a competitor or potential competitor: agree an agenda reviewed by legal, and avoid discussing current or future prices, discounts, bids, capacity, customers or strategy.
- If evaluation requires sensitive data: use a clean team (people not involved in commercial decisions), aggregated or historical data, and written protocols.
- Exclusive territories, customer allocation or non-compete obligations need specialist review; between competitors they can be treated as serious infringements.
- Minutes should record what was discussed; leave and document if inappropriate topics arise.

Freshness: discount rates, screening lists and legal guidance change; confirm current approved values and rules; last reviewed 2026-12.
