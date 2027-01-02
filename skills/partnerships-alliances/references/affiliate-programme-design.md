# Affiliate programme design

Load this reference when designing, launching, auditing or fixing an affiliate or referral programme: publishers, creators, coupon and review sites, or customers who are paid a commission per attributed sale or sign-up. Broader partner tiers and route-to-market economics are in [partner-programme-and-economics.md](partner-programme-and-economics.md). Contract wording goes to `legal-contract-management`, tracking and parameter hygiene to `marketing-operations`, and advertising disclosure rules to `digital-marketing` and the applicable consumer-protection law.

## 1. Decide whether an affiliate programme fits

An affiliate programme pays only after a tracked conversion, so it suits products where a third party's recommendation influences the purchase and where the margin can fund a commission. Check before building:

| Question | Proceed when | Stop or redesign when |
| --- | --- | --- |
| Is there margin to share? | Commission ceiling from section 2 is at least the rate publishers in the category expect | Ceiling is below market rates; publishers will not join or will push low-quality traffic |
| Can conversions be attributed reliably? | Server-side conversion record with order id and refund status is available | Only client-side pixels that ad blockers or consent choices remove |
| Is there a recommendable audience? | Publishers, creators or customers already talk about the category | The product is bought through procurement or tender, where referrals rarely drive the decision |
| Can someone own it? | A named manager has weekly time for recruitment, approvals and fraud review | Nobody will review conversions; unreviewed programmes attract abuse |

## 2. Commission ceiling from unit economics

Derive the maximum sustainable commission before looking at competitor rates. Work per order:

1. Contribution per order = average order value x gross margin, after payment fees and fulfilment.
2. Expected refund loss = refund rate x contribution (or the full order value when refunds return cash but not goods).
3. Compare with the current blended cost to acquire a customer through paid channels. An affiliate commission above paid CAC only makes sense when affiliate customers show better retention or lifetime value, measured rather than assumed.
4. Ceiling = the smaller of (contribution minus refund loss minus a minimum retained margin) and paid CAC adjusted for lifetime-value difference.
5. Set the launch rate below the ceiling so there is room for performance tiers and promotions without breaching it.

Illustrative only: order value 80, gross margin 60 % gives contribution 48; refund rate 8 % removes about 3.8; keeping a minimum margin of 20 leaves a ceiling of about 24 (30 % of order value). If paid CAC is 18 and affiliate customers retain no better, cap at about 18 (22.5 %) and launch near 15 %. For subscriptions, state whether commission is a one-off on the first payment or recurring for a fixed number of months; recurring commission needs a churn assumption and a cap.

## 3. Attribution and payout rules

| Rule | Decision to record | Guidance |
| --- | --- | --- |
| Attribution window | Days between click and conversion that still earn commission | Match the category's typical consideration time; longer windows pay for sales that would have happened anyway |
| Model | Last affiliate click, first click, or none when a paid ad or direct visit came last | Decide how affiliate clicks interact with other channels; publish the rule before launch |
| Commission lock | Days after the order before commission is approved for payment | Set at or beyond the refund or cancellation window so refunded orders never pay |
| Clawback | What happens when a paid order is later refunded or charged back | State the clawback right in the terms and offset it against future payouts |
| Payout | Threshold, frequency, currency, tax forms | Collect tax and identity details before the first payout |
| Self-referral | Whether affiliates may earn on their own purchases | Usually prohibited; detect by matching payment, address or device data within privacy limits |

Write these rules into the terms and the tracking configuration together, so the contract and the system cannot disagree.

## 4. Terms that prevent common abuse

The programme terms (reviewed by legal) should at least cover:

- **Brand keyword bidding:** whether affiliates may bid on the brand name, misspellings or brand-plus-coupon terms in search ads. Most programmes prohibit it because it pays commission for customers already searching for the brand.
- **Coupon code leakage:** codes issued to one affiliate appearing on coupon aggregators. Decide whether code-only attribution pays, and to whom, when a code is used without a click.
- **Cookie stuffing and forced clicks:** setting tracking cookies without a genuine click, for example through hidden frames, pop-unders or browser extensions.
- **Trademark and content use:** approved logos, claims the affiliate may and may not make, and prohibited sites or content categories.
- **Disclosure:** affiliates must disclose the commercial relationship clearly and close to the recommendation, as required by the applicable rules (for example the US FTC Endorsement Guides, 16 CFR Part 255).
- **Enforcement:** the right to withhold or reverse commission, suspend, and terminate, with a notice and evidence process.

## 5. Incrementality of coupon and cashback sites

Coupon, cashback and loyalty sites often capture the last click on customers who were already at checkout. Before paying them full rates:

- Compare the share of their conversions where the visit to the partner site happened after the cart was created; a high share signals low incrementality.
- Run a holdout or time-boxed pause and compare total conversion rate, not only affiliate-attributed conversions.
- Consider a lower commission tier, a fixed placement fee, or exclusion of existing customers for this partner type.

Treat these checks as proxies; only a controlled test estimates incremental sales.

## 6. Launch test orders

Before launch and after every tracking change, place tagged test orders and record the result:

| Test | Expected result |
| --- | --- |
| Click then purchase within the window | One conversion credited to the correct affiliate at the configured rate |
| Click then purchase after the window | No commission |
| Two affiliates' clicks before purchase | Credit follows the published model |
| Purchase with a leaked code, no click | Behaviour matches the code-attribution rule |
| Purchase then full refund inside the lock period | Commission reversed before approval |
| Purchase with consent declined | Behaviour matches the consent design and privacy notice |

## 7. Recruitment, tiers and health metrics

- Recruit by audience fit first: publishers whose readers match the customer profile, then existing customers, then creators. Record why each applicant was approved or declined.
- Use a small number of tiers based on quality (approved sales after refunds, refund rate, customer retention), not raw clicks.
- Weekly health review: active affiliates, approved revenue by affiliate, reversal and refund rate by affiliate, share of revenue from the top five affiliates (concentration risk), new-customer share, and conversion rate by partner type.

## 8. Enforcement ladder and evidence log

| Step | Trigger example | Action |
| --- | --- | --- |
| 1. Notice | First minor breach (missing disclosure, unapproved claim) | Written notice with deadline to fix |
| 2. Withhold | Repeat breach or suspicious pattern under review | Hold unapproved commissions for the affected period |
| 3. Reverse | Confirmed breach (brand bidding, self-referral) | Reverse commission for the affected conversions |
| 4. Terminate | Fraud such as cookie stuffing, or repeat confirmed breaches | End the agreement per its terms and stop tracking |

Keep an evidence log for every action: date, affiliate, rule breached, evidence (screenshots, search-ad captures, click-to-order timing, order ids), decision, decider and communication sent. Serious or fraud cases go to legal before termination.

## 9. Failure modes

- Commission set by copying a competitor rate, exceeding the unit-economics ceiling.
- Payout before the refund window closes, with no clawback right.
- Paying coupon sites full rates for customers who were already checking out.
- Terms that are silent on brand bidding, so the largest affiliate is a search-ad arbitrageur.
- Tracking changes shipped without test orders, silently mis-crediting or double-paying.
- Affiliates publishing undisclosed endorsements or claims the business cannot substantiate.
