# Sourcing segmentation and bid evaluation

Implementation detail for the `procurement` skill: how to score a category portfolio, choose a sourcing route and run a gated, weighted evaluation that survives challenge.

## 1. Category segmentation scoring

Score each category on two axes from 1 (low) to 5 (high). Use evidence, not opinion, and record the data date.

**Profit impact** (average of the factors that apply):

| Factor | 1 | 3 | 5 |
|---|---|---|---|
| Share of addressable spend | under 1 percent | 2 to 5 percent | over 10 percent |
| Effect on product quality or service | cosmetic | noticeable | defines the offer |
| Effect on margin of a 5 percent price change | negligible | material to one product line | material to company margin |
| Growth or strategic importance | declining | stable | core to strategy |

**Supply risk** (average of the factors that apply):

| Factor | 1 | 3 | 5 |
|---|---|---|---|
| Qualified sources | more than 5 | 2 to 3 | 1 |
| Time to qualify a replacement | days | weeks to 3 months | more than 6 months |
| Market structure | buyer's market | balanced | supplier oligopoly or allocation |
| Specification uniqueness | standard catalogue | configured | custom, tooled or certified |
| Geographic, regulatory or capacity concentration | dispersed | partial | one region or one plant |

Quadrant thresholds: 3.0 on each axis is a workable default; adjust only with a written reason.

| Category | Impact | Risk | Quadrant | Strategy in one line |
|---|---|---|---|---|
| Corrugated packaging | 3.8 | 1.8 | Leverage | Consolidate volume, tender every 2 to 3 years, index-linked pricing |
| Custom injection-moulded housing | 4.2 | 4.0 | Strategic | Long-term agreement, tool ownership, second tool at an alternative moulder |
| Specialty sensor with one certified maker | 1.9 | 4.4 | Bottleneck | Safety stock, last-time-buy watch, design-in an alternative |
| Office supplies | 1.2 | 1.1 | Non-critical | Catalogue and purchasing card, minimise transaction cost |

Re-score when the number of sources changes, after a disruption, when a specification changes, or at least annually for strategic and bottleneck categories.

## 2. Choosing the sourcing route

| Signal | Route |
|---|---|
| Specification fixed, several qualified suppliers, value above the quotation threshold | RFQ with sealed prices; reverse auction if at least three qualified bidders and price is the only differentiator |
| Solution design varies between suppliers | RFP with output specification; optional shortlist presentations |
| High value, high complexity, uncertain market | Multi-stage: RFI, prequalification, RFP, best and final offer |
| Recurring need across many users | Framework or catalogue with call-off rules |
| Only one capable source | Documented single-source justification: market evidence, why alternatives fail, price reasonableness check (should-cost or benchmark), approver above normal level |
| Public body | Follow the procedure mandated by the applicable procurement law and thresholds (jurisdiction-specific; confirm locally) |

## 3. Evaluation design (lock before release)

1. **Gates (pass or fail)**: legal entity verified; restricted-party screening clear; required insurance; required certification; compliance with every mandatory technical requirement; acceptance of non-negotiable terms. A failed gate removes the bid from scoring; record the reason.
2. **Criteria and weights**: derive from the category strategy. Example for a leverage-to-strategic equipment purchase: price 35, technical capability 30, delivery and lead time 15, supplier risk 10, sustainability 10.
3. **Scale with anchors**: 0 = not addressed, 2 = major gaps, 5 = meets requirement, 8 = exceeds with evidence, 10 = exceeds materially with verified evidence. Anchors reduce evaluator drift.
4. **Price normalisation**: ratio method, price score = lowest compliant price / bid price x 10.
5. **Panel**: at least three evaluators for material awards; independent scoring first, then moderation. Price is opened and scored by someone outside the technical panel where feasible, so technical scores are not anchored by price.
6. **Tie-break**: stated in advance, for example higher technical score wins.

## 4. Worked evaluation

Three bids pass every gate.

| Bidder | Price | Price score | Technical | Delivery | Risk | Sustainability |
|---|---|---|---|---|---|---|
| A | 412,000 | 9.44 | 8.2 | 7 | 8 | 6 |
| B | 389,000 | 10.00 | 6.4 | 8 | 5 | 5 |
| C | 455,000 | 8.55 | 9.0 | 6 | 7 | 8 |

Price score for A = 389,000 / 412,000 x 10 = 9.4417 (shown rounded as 9.44; totals use the unrounded score). Weighted total for A:

```text
(35 x 9.4417 + 30 x 8.2 + 15 x 7 + 10 x 8 + 10 x 6) / 10 = 82.15 out of 100
```

| Bidder | Weighted total (35/30/15/10/10) | Rank | Sensitivity total (50/15/15/10/10) | Rank |
|---|---|---|---|---|
| A | 82.15 | 1 | 84.01 | 1 |
| B | 76.20 | 3 | 81.60 | 2 |
| C | 80.92 | 2 | 80.25 | 3 |

Interpretation: B is cheapest but loses on technical capability and supplier risk. Raising price weight to 50 moves B to second but A still wins, so the award to A is robust to that weight shift. If the winner changes under a plausible weight shift, the decision is a judgement call that the approver must make explicitly, not an arithmetic result.

## 5. Moderation and records

- Flag any criterion where evaluator scores differ by more than 2 points; discuss evidence, not preferences; record the moderated score and the reason.
- Never average away a disqualifying observation (for example an unsafe method statement); route it back to the gate.
- Keep: evaluation design with timestamp, all bids, clarification log, individual and moderated scores, calculation sheet, sensitivity result, conflict declarations, approval.
- Debrief unsuccessful bidders with their own scores and the reasons, without disclosing other bidders' confidential information.

## 6. Due-diligence depth by segment

| Segment | Minimum diligence | Enhanced diligence (add when risk indicators exist) |
|---|---|---|
| Non-critical | Legal entity, restricted-party screening, bank detail verification | none unless indicators |
| Leverage | Above plus financial check, quality certificate, reference | Site audit if quality-critical |
| Bottleneck | Above plus capacity, continuity plan, sub-tier sources | Inventory or capacity reservation, escrow of tooling or drawings |
| Strategic | Above plus on-site audit, security and data assessment, labour and environmental risk review of high-risk tiers | Independent audit, ongoing monitoring feeds, joint risk plan |

High-risk indicators include sector or sourcing regions with known labour or environmental abuse, conflict-affected areas, unusual ownership structures, requests to pay third parties, and prices far below should-cost.

## 7. Process controls checklist

- Requisition approved by budget owner before sourcing.
- Spend aggregation check: same supplier or category across 90 days compared with the approval threshold to detect splitting.
- Conflict-of-interest declaration by every evaluator per event.
- Bid receipt controlled (time-stamped, sealed until the deadline).
- Award approved at the right authority level; approver did not score.
- PO created from the awarded price list; any deviation needs a contract change.
- Three-way match tolerances agreed (for example quantity exact, price within a small absolute or percentage tolerance set by finance).
