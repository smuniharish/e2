# Public-company investment research

Use when corporate development, strategy or treasury teams analyse listed companies: competitors, potential targets, partners, or the company's own peer group. It gives research structures, not investment advice; decisions to buy or sell securities belong to authorised people under their firm's compliance rules.

## 1. Information guardrails
- **Must:** Do not use, or help anyone act on, material non-public information (MNPI) about a listed issuer; if material information that may not be public reaches the work (for example from deal discussions, a supplier, an employee or an expert network), stop using it, record what was received and when, and escalate to compliance or legal before any further analysis of that issuer.
- Material means a reasonable investor would likely consider it important, or it would likely move the price if public. Public means disseminated to the market through recognised channels (regulatory filings, press releases, public webcasts), not merely known to some people.
- Check restricted and watch lists before starting work on an issuer, and respect information barriers and clean-team rules (see [Valuation, diligence and integration](valuation-diligence-integration.md) section 9).
- Label every output "Research for internal discussion; not investment advice or a recommendation to buy or sell any security."

## 2. Source posture and timestamps
Every figure carries a source, the time it was observed and a posture label:

| Label | Meaning |
|---|---|
| Reported | Taken from the issuer's filing or release; cite document, period and page or table |
| Consensus | Aggregated analyst estimates; cite provider and date, with the number of estimates |
| Estimated | Our calculation or model output; state the method |
| Opinion | Judgement, including management statements about the future and third-party views |

Keep reported facts, consensus and opinion in separate columns or sections; never blend them in a single number. Align the accounting basis before comparing (GAAP versus adjusted measures, continuing versus total operations, restated prior periods, currency, fiscal calendar) and record the reconciliation for any adjusted measure, using the issuer's own reconciliation to the closest standard measure.

## 3. Reading annual and interim reports
Read in this order for a first pass:
1. Business description and segments: what is sold, to whom, and how segments are defined.
2. Risk factors: compare with last year and flag added, removed or reworded risks.
3. Management's discussion and analysis: drivers of change, liquidity, capital resources, known trends and critical accounting estimates.
4. Financial statements and notes: revenue recognition and disaggregation, segment note, debt and covenants, leases, commitments and contingencies, related parties, subsequent events, tax.
5. Auditor's report (opinion type, key or critical audit matters, going-concern language) and controls reports.
6. Legal proceedings, changes in accountants, and exhibits for material contracts.

Comparison steps:
- Period over period: line items, margins, working-capital days and cash conversion, with explanations from MD&A matched to the numbers.
- Disclosure changes: diff the text of accounting policies, risk factors, segment definitions and critical estimates against the prior filing.
- Revenue disaggregation: by product, geography, customer type and timing (point in time versus over time); track remaining performance obligations, contract assets and liabilities, and concentration of customers.

Accounting red-flag checklist (each is a question to investigate, not proof of a problem):
- Revenue growing much faster than cash from operations, or receivables days rising.
- Inventory building faster than sales; capitalised costs rising as a share of spend.
- Frequent changes in segment definitions, non-standard measures or their definitions.
- Large or recurring "one-off" charges excluded from adjusted measures.
- Changes in auditor, late filings, restatements, material weaknesses, going-concern doubts.
- Related-party transactions, aggressive estimates changes (useful lives, reserves), unusual quarter-end transactions.

## 4. Thesis and monitoring
**Thesis document**
1. Variant perception: what we believe that differs from the consensus, and why the market may be wrong.
2. What is priced in: the assumptions implied by the current price (for example reverse the valuation to find the implied growth or margin).
3. Pillars: three to five specific claims the thesis depends on.
4. Falsifiers: for each pillar a measurable signal, threshold and date that would prove it wrong, with the origin of the threshold (historical range, guidance, peer data).
5. Bull, base and bear cases with drivers, valuation for each and probabilities that sum to one; the probability-weighted value and the range.
6. Catalysts and key risks.
7. Decision requested and what would change it.

**Catalyst register**: event, expected date and date confidence (confirmed, estimated, speculative), expected impact on which pillar, direction and size, source, and a check that the entry rests only on public information.

**Thesis tracker**
- Log evidence append-only: date, source, posture label, pillar affected, and whether it supports, weakens or is neutral. Corrections are new entries that reference the earlier one.
- Review pillars against their thresholds on a set cadence and after each catalyst.
- Schedule a red-team review at least quarterly and before any material decision: someone not invested in the thesis argues the opposing case; record the arguments, the response and any changes.

## 5. Earnings analysis
- **Before the event**: record timestamped expectations (consensus, prior guidance, our estimate) on the same accounting basis the company will report.
- **Results versus expectations**: compare reported results with those expectations line by line; separate the effect of currency, acquisitions, disposals and one-off items.
- **Guidance deltas**: tabulate each guided metric with prior guidance, new guidance, midpoint change and whether the basis or definition changed. Keep guidance changes separate from reported results.
- **Consistency across quarters**: compare management statements and key metrics with the previous four quarters' calls and releases; note dropped metrics, new metrics and changes in emphasis.
- **Answer quality**: note answers that do not address the question, switch to a different metric, or defer without reason. Treat these as prompts for follow-up questions, not as evidence of concealment; many have innocent explanations (legal limits on forward statements, time pressure).
- **Quarterly note**: headline versus expectations, guidance table, thesis pillar updates, new questions, and the posture label on every statement.

## 6. Company profile
One page with: as-of timestamp; business description; segments and revenue mix; key reported financials for recent periods; balance-sheet and liquidity summary; ownership and management; valuation multiples with price and date; consensus estimates in a separate block with provider and date; our view in a separate opinion block. Every figure has a source.

## 7. Idea funnel and coverage initiation
- **Funnel**: screen on stated criteria, then test each candidate for a variant perception (where might consensus be wrong?) and an expectations test (what must happen to justify the current price, and is that more or less likely than the market implies?). Record why candidates are dropped.
- **Initiation**: key debates and our position on each, with evidence; valuation triangulated from at least two methods (intrinsic, multiples, sum of the parts) and reconciled; target value logic showing the chosen method, inputs and horizon; risks. Label evidence confidence (high, medium, low) separately from readiness to act, because strong evidence on a minor debate does not make a decision ready.

## 8. Event-driven and position analysis
**Announced deal spread** (cash offer): spread = (offer price − current price) / current price. With a downside price *D* if the deal fails, the market-implied completion probability is approximately *p* = (current price − *D*) / (offer price − *D*). Check each scenario set (complete, fail, higher bid) has probabilities that sum to one and that the expected value matches the assumptions. Adjust for time to close, dividends and the financing cost.

**Long and short positions**
- Variant wedge: the specific difference between our view and consensus, and the evidence that will reveal who is right.
- Scenario expected value from section 4, and explicit rules: entry level, add level, trim level and exit (thesis broken by a falsifier, target reached, or time stop).
- Short side: borrow availability and cost, recall risk, short interest and days to cover, squeeze risk around catalysts, and unlimited loss potential; size accordingly.
- Pair trades: state the hedge ratio and method (dollar neutral, or beta neutral using estimated betas and their estimation window) and monitor the correlation that the pair depends on.
- Every output carries the non-advice label in section 1.

**Possible MNPI** during event work (for example rumours traced to insiders, or leaks about deal terms) follows section 1: stop and escalate.

## 9. Memo structure
1. Decision requested and recommendation for internal discussion.
2. Thesis and variant perception.
3. What is priced in.
4. Cases, valuation and expected value.
5. Catalysts.
6. Risks and falsifiers.
7. Evidence table with posture labels (verified from filings, estimated, opinion).
8. Compliance checks done (restricted list, MNPI review) and the non-advice label.
