# Supplier scorecard and risk

Implementation detail for the `vendor-management` skill.

## 1. Metric library

Pick four to six metrics per supplier type. Each needs a definition, data source, period, floor (score 0), target (score 100) and owner.

| Metric | Definition | Data source | Lower is better? |
|---|---|---|---|
| OTIF | Lines delivered complete within the agreed window / lines due | Receipts vs PO due dates | No |
| On-time only | Lines received within the window regardless of quantity | Receipts | No |
| Defect ppm | Rejected units / received units x 1,000,000 | Incoming inspection, nonconformance reports | Yes |
| Service level attainment | Periods meeting the contracted service level / periods | Monitoring or ticketing | No |
| Corrective-action closure on time | Actions closed by due date and verified effective / actions due | Corrective-action log | No |
| Invoice accuracy | Invoices matching PO and receipt first time / invoices | Accounts payable match results | No |
| Compliance currency | Required certificates, insurance and attestations in date / required | Supplier file | No |
| Responsiveness | Median hours to acknowledge a priority request | Ticketing or email log | Yes |
| Cost performance | Realised price vs contract or index-adjusted price | Invoice data | Depends |

Definition rules: write down the delivery window (for example minus 2 to plus 0 days of the confirmed date), whether partial lines count, whether customer-caused delays are excluded and which date is the date of record (dock receipt, not goods-receipt posting).

## 2. Linear scoring and composite

```text
score = clamp((actual - floor) / (target - floor), 0, 1) x 100
```

For lower-is-better metrics, floor is the worse (higher) value, so the same formula works.

Worked example, one quarter:

| Metric | Actual | Floor | Target | Score | Weight |
|---|---|---|---|---|---|
| OTIF | 93.5 percent (449 of 480 lines) | 85 | 98 | 65.4 | 30 |
| Defect ppm | 600 (1,200 of 2,000,000) | 2,000 | 200 | 77.8 | 25 |
| Corrective-action closure on time | 70 percent | 50 | 100 | 40.0 | 15 |
| Invoice accuracy | 97 percent | 90 | 100 | 70.0 | 15 |
| Compliance currency | 100 percent | 0 | 100 | 100.0 | 15 |

Composite = (30 x 65.4 + 25 x 77.8 + 15 x 40 + 15 x 70 + 15 x 100) / 100 = 70.6, amber.

Read the components, not only the composite: delivery and corrective-action closure drive the result. The improvement plan targets those two, and a red band would apply automatically if any hard gate (safety, data breach, sanctions, forced labour, lapsed mandatory certificate) were breached.

Trend matters more than one period: use a rolling three-period view and require two consecutive periods in a band before changing commercial consequences, except for hard gates.

## 3. Risk register for a critical supplier

Score likelihood and impact from 1 to 5 with written anchors. Residual risk uses only controls with evidence.

| Dimension | Example risk | Inherent L x I | Verified controls | Residual L x I | Treatment |
|---|---|---|---|---|---|
| Financial | Supplier liquidity stress | 3 x 5 = 15 | Quarterly credit monitoring | 2 x 5 = 10 | Qualify second source, shorten payment exposure |
| Operational | Single plant capacity | 3 x 4 = 12 | Capacity reservation clause | 2 x 4 = 8 | Buffer stock of 4 weeks |
| Cyber and data | Supplier holds customer data | 3 x 5 = 15 | Certification plus annual penetration-test summary reviewed | 2 x 5 = 10 | Incident-notification clause, access review |
| Human rights | High-risk sourcing region for a raw material | 3 x 4 = 12 | None verified (questionnaire only) | 3 x 4 = 12 | Sub-tier mapping, independent audit |
| Concentration | 80 percent of category with one source | 4 x 4 = 16 | None | 4 x 4 = 16 | Dual-source plan |

Escalate residual scores of 15 or more (or the organisation's appetite threshold) to the risk owner named in the escalation matrix.

## 4. Concentration

Herfindahl-Hirschman index: sum of squared percentage shares. Shares of 50, 30 and 20 percent give 2,500 + 900 + 400 = 3,800. Values approach 10,000 as one source dominates. Also check hidden concentration: two suppliers buying the same sub-component from the same plant, or using the same cloud region.

## 5. Trigger monitoring between reviews

- Certificate, licence or insurance expiry within 60 days.
- Credit rating or payment-behaviour deterioration.
- Ownership change, merger or key-person loss.
- Security incident notification or credible breach report.
- Sanctions or restricted-party list change.
- Adverse media on labour, environmental or corruption issues.
- Repeat nonconformance on the same failure mode.
- Price increase request outside the indexation clause.

Each trigger has an owner, a response time and a documented outcome.

## 6. Corrective-action request structure

1. Problem description with data (what, where, when, how many).
2. Containment within 24 to 72 hours depending on severity (quarantine, sort, replace).
3. Root cause with evidence (use a structured method, see `root-cause-analysis`).
4. Permanent corrective action and implementation date.
5. Effectiveness check: the metric to watch and the period (for example zero recurrence in the next 3 deliveries or 90 days).
6. Closure approved by the buyer's quality or service owner, not the supplier.

## 7. Review agenda (Tier 1)

1. Scorecard trend and component drivers.
2. Open corrective actions and overdue items.
3. Risk register changes and triggers since last review.
4. Upcoming contract events: price reviews, renewals, notice dates.
5. Sub-tier changes and continuity tests.
6. Improvement and innovation proposals.
7. Actions with owners and dates.

## 8. Exit plan template

| Element | Content |
|---|---|
| Trigger conditions | Material breach, insolvency, red band for two periods, strategic change |
| Alternatives | Qualified or qualifiable sources, in-house option, time to qualify |
| Transition steps | Notice, parallel running, knowledge transfer, inventory and tooling transfer |
| Data | Inventory of data held, return format, deletion certificate, retention exceptions |
| Access | Accounts, keys, badges, integrations to revoke and the order to do it |
| Cost and time | Estimated transition cost and duration, last tested date |
| Contract hooks | Termination assistance clause, notice period, step-in rights where agreed |
