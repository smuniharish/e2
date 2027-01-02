# Negotiation preparation worksheet

Use this worksheet before any negotiation where price, term or risk allocation will move. Fill it in writing, get the reservation point approved, and keep it confidential to the deal team.

## 1. Frame

| Field | Entry |
|---|---|
| Counterpart organisation and deal | |
| Decision makers and their roles (economic buyer, procurement, legal, user lead) | |
| Process type (relationship, competitive tender, e-auction, renewal) | |
| Verified deadlines and their evidence | |
| Asserted deadlines not yet verified | |
| Our approval limits (person, discount %, term, liability, payment) | |

## 2. Issue matrix

List every issue that can move. Weight priorities so they sum to 100 for each side (counterpart weights are estimates).

| Issue | Our interest | Our weight | Opening | Target | Reservation | Their likely interest | Their est. weight | Evidence and confidence |
|---|---|---|---|---|---|---|---|---|
| Annual price | Margin, price integrity | 40 | | | | Budget fit | 45 | |
| Term length | Predictable revenue | 20 | | | | Flexibility | 15 | |
| Payment timing | Cash flow | 10 | | | | Cash flow | 10 | |
| Annual uplift cap | Inflation protection | 10 | | | | Budget certainty | 15 | |
| Implementation scope | Delivery risk | 10 | | | | Time to value | 10 | |
| Reference or case study | Marketing proof | 10 | | | | Low cost to give | 5 | |

Trades are attractive where our weight is high and theirs is low (and vice versa): in the table above, a reference and term length are cheap for them to give and valuable to us; uplift caps and implementation scope are valuable to them.

## 3. Alternatives and reservation point

1. List our alternatives if no agreement is reached (redeploy capacity, pursue another opportunity, extend the current contract, partner-led sale). Pick the best one: that is our BATNA.
2. Translate the BATNA into a reservation point per issue and for the whole package. Include the cost and risk of pursuing the alternative.
3. Estimate the counterpart's BATNA: competing quote, internal build, status quo, doing nothing. Add their switching costs (migration, retraining, parallel running, contract exit fees) because they raise their reservation price.
4. ZOPA = range between our reservation point and their estimated reservation point. Record the width and confidence.

## 4. Worked example (illustrative inputs, not benchmarks)

A software vendor sells a three-year subscription. List price is 400,000 per year.

Seller side:
- Reservation point: 300,000 per year (below this, margin after cost-to-serve falls under the approved floor; approved by the deal desk).
- Target: 360,000 per year.
- BATNA: redeploy the implementation team to a pipeline deal already contracted to start next quarter.

Buyer side (estimated from evidence):
- Competing quote reported by the buyer and consistent with public list prices: 310,000 per year.
- Switching cost to the competitor: one-off migration estimated at 90,000, spread over the three-year term = 30,000 per year.
- Estimated buyer reservation price = 310,000 + 30,000 = 340,000 per year.

ZOPA = 300,000 to 340,000 per year, width 40,000. The seller's 360,000 target lies outside the estimated ZOPA, so the seller must either show value that raises the buyer's reservation price (for example lower implementation risk or faster time to value, both verifiable) or add issues so the package, not the headline price, carries the value.

Concession plan for the headline price, each step conditional:

| Step | Offer per year | Step size | Condition requested |
|---|---|---|---|
| Opening | 385,000 | | Rationale: list less a standard multi-year allowance |
| 1 | 372,000 | 13,000 | Three-year commitment |
| 2 | 364,000 | 8,000 | Annual payment in advance |
| 3 | 360,000 | 4,000 | Public reference and case study within 6 months |

Step sizes shrink (13,000, 8,000, 4,000), signalling that the floor is near. At 360,000 the three-year total contract value is 1,080,000 and the discount against list is 10.0 percent.

If the buyer holds at 340,000, compare packages instead of cutting further:

- Package A: 352,000 flat for three years. TCV = 1,056,000.
- Package B: 340,000 in year 1 with 5 percent annual uplifts. TCV = 340,000 + 357,000 + 374,850 = 1,071,850.

Package B meets the buyer's year-one budget and yields more total value to the seller than Package A. Present A and B together as MESO and learn which the buyer prefers.

### Valuing payment timing

Annual payment in advance versus quarterly payments of 90,000 at the start of each quarter, with an 8 percent annual cost of capital:

PV(quarterly) = sum over t in {0, 0.25, 0.5, 0.75} of 90,000 / (1.08)^t = about 349,840.

Annual in advance is worth 360,000, so moving to annual payment is worth about 10,160 to the seller in year one. That is the most the seller should give for it in price terms; step 2 above gives 8,000, which is inside that value.

```python
r = 0.08
pv_quarterly = sum(90_000 / (1 + r) ** t for t in (0, 0.25, 0.5, 0.75))
print(round(pv_quarterly, 2), round(360_000 - pv_quarterly, 2))  # 349839.68 10160.32
tcv_b = 340_000 + 340_000 * 1.05 + 340_000 * 1.05 ** 2
print(round(tcv_b, 2))  # 1071850.0
```

Use your organisation's own cost of capital and check whether payment timing affects revenue recognition or tax; finance decides.

## 5. MESO design

1. Choose three to five issues with different weights for each side.
2. Build two or three packages that are equal in value to you (same NPV or margin within a small tolerance).
3. Vary the mix: one price-led, one term-led, one scope-led.
4. Present them together and ask which is closest; the choice reveals priorities and lets you refine without conceding on all fronts.

## 6. Anchoring and countering

- Making the first offer: justify it with objective criteria (list price, published index, comparable contract, cost data). Name a precise figure rather than a round number only if you can defend its derivation.
- When they anchor first: do not counter immediately. Restate your target, recall your BATNA and their likely reservation price, ask how they derived the number, then counter from your own reference point.
- Never anchor with a fabricated competing offer or false constraint.

## 7. Discovery question bank for negotiations

- What would happen if you made no change this year?
- How will the final decision be made, and who signs?
- Which parts of the proposal matter most to your stakeholders, and which matter least?
- What would make a longer commitment attractive or risky for you?
- What budget or approval rules constrain the structure (fiscal year, capital versus operating spend, payment terms policy)?
- What would you need to see to be confident about implementation risk?
- If price were resolved, what else would stop you signing?

## 8. Tactic recognition and response

| Tactic observed | Response |
|---|---|
| "Final offer" with no rationale | Ask what would make it acceptable to them to move; restate value and alternatives |
| Nibbling after agreement | Treat as a new request; ask for a reciprocal concession |
| Good cop, bad cop | Address the decision maker's interests directly; do not negotiate against yourself |
| Sudden new decision maker | Re-confirm decision process; do not reopen agreed points unilaterally |
| Silence after your offer | Wait; do not fill the gap with a concession |
| Request for confidential information about other customers | Decline; offer aggregated, approved information only |

## 9. Close-out checklist

- [ ] Final package is above the reservation point on the common value scale.
- [ ] Every concession has a condition and an approver in the concession log.
- [ ] Proposal, order form, contract and billing set-up match.
- [ ] Special terms, reasons and owners are handed to delivery, finance and renewal owners.
- [ ] Gifts, partner fees, rebates and public-official contacts were reviewed for anti-bribery risk.
- [ ] No competitor information was exchanged and no resale price was fixed for a reseller.
- [ ] Retrospective notes record which trades created value.

Freshness: approval thresholds, cost of capital and legal requirements are organisation- and jurisdiction-specific; confirm current values; last reviewed 2026-12.

## 10. Proposal document structure
A written proposal turns the agreed position into something the buyer can circulate internally. Keep it consistent with what was said in the room.

1. Summary: the buyer's problem in their words, the proposed outcome and the decision requested, on one page.
2. Current situation and success measures agreed in discovery, with baselines.
3. Proposed solution and scope: what is included, what is excluded, assumptions and dependencies on the buyer.
4. Implementation plan: phases, milestones, roles on both sides, acceptance criteria.
5. Evidence: relevant references or results you are permitted to share, labelled as examples, not guarantees.
6. Commercials: options (MESO packages from section 5) with price, term, payment timing and what changes between options.
7. Terms summary: key contractual positions and deviations from standard terms.
8. Risks and mitigations on both sides.
9. Validity date and next steps with named owners and dates.

- **Should:** Route pricing exceptions, non-standard terms, liability, indemnity, data-protection and service-level commitments through `legal-contract-management` (and finance for pricing authority) before the proposal is sent, and record the approval.
- **Should:** Check that every commitment in the proposal can be delivered and matches the draft contract; a proposal that contradicts the contract invites dispute.
