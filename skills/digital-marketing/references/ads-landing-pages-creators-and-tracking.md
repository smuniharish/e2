# Ad creative, landing pages, creators and conversion tracking

Craft and audit methods for paid media. Experiment statistics, attribution limits and launch QA are in [measurement-and-experimentation.md](measurement-and-experimentation.md); claim substantiation is owned by `product-marketing`.

## 1. Ad creative workflow

1. **Angle and hook inventory.** List angles (the reason to care: save time, reduce risk, status, cost) separately from hooks (the opening that earns attention: a question, a number, a customer quote, a contrast). Generate several hooks per angle so tests compare angles, not just wording.
2. **Count against field limits.** Check each field against the placement's character limit and its truncation point on mobile. For example, Google responsive search ads allow up to 15 headlines of 30 characters, 4 descriptions of 90 characters and two 15-character path fields, with double-width scripts counting twice. Other platforms and placements differ; read the current specification for each one.
3. **Combinability.** Where the platform assembles headlines and descriptions in any order, every headline must read correctly next to every other and with any description; avoid a headline that only works after another, and pin sparingly because pinning reduces the combinations tested.
4. **Call to action:** the verb in the copy matches the button label and what happens next on the landing page.
5. **Variant matrix:** change one variable per variant (angle, hook, visual or call to action) so results are attributable; record the hypothesis for each.
6. **Pre-launch policy screen:**
   - no wording that asserts or implies knowledge of a person's sensitive attributes (health, finances, religion, sexual orientation and similar), and no targeting that platforms restrict for those categories;
   - restricted categories (finance, health, alcohol, gambling, housing, employment, political) checked against platform rules and law;
   - superlatives and comparisons substantiated before publishing;
   - competitor trademarks in copy or keywords cleared with legal;
   - the ad is identifiable as advertising.

## 2. Landing page conversion audit

Audit before testing. For each page:

| Area | Check |
|---|---|
| Message match | Headline and offer repeat the ad's promise, wording and visual; the keyword or audience intent is answered |
| First viewport (mobile first) | What it is, who it is for, the offer, one primary action and a trust signal are visible without scrolling |
| Section order | Follows the visitor's questions (what, why believe, how it works, cost, risk, next step); longer for cold traffic and expensive decisions, shorter for warm traffic |
| Form friction | Every field has a stated reason to exist now; remove or defer fields that can be collected later; visible labels (not placeholders only); errors explain how to fix them; buttons state the outcome ("Get my quote") |
| Trust placement | Each proof item (review, logo, guarantee, security note, data point) sits next to the objection it answers |
| Post-conversion path | Confirmation page and email set expectations and the next step; tracking fires once |
| Performance and accessibility | Fast load on mobile networks; meets the organisation's accessibility standard (contrast, keyboard use, labels, error identification) |

**Data sufficiency before claiming a problem:** state the traffic, conversions and period behind every finding; with too few conversions to detect the expected change within a reasonable time (use the sample-size method in the measurement reference), do not A/B test; make sequential changes with before-and-after monitoring and label conclusions as low confidence.

**Findings format:** split into **defects** (broken, inaccessible, mismatched, or misleading: fix now, no test needed) and **test candidates** written as hypotheses ("Because we observed X, changing Y for audience Z will increase metric M"), each with priority by expected impact, confidence and effort. Tests must not reduce accessibility in any variant.

## 3. Creator partnerships

Vetting scorecard (score each 1 to 5 with evidence):
- **Audience match:** first-party audience analytics from the creator (location, age, interests) compared with the target segment; request screenshots or platform exports rather than relying on third-party estimates.
- **Authenticity:** engagement consistent with audience size over time; comments relevant to the content; no sudden follower spikes; signs of bought followers or engagement are disqualifying.
- **Brand safety:** review a meaningful sample of past content for conflicts with brand values, prior undisclosed ads, competitor deals and controversies.
- **Performance history:** results of past sponsored posts relative to organic ones.

Contract and disclosure terms are agreed with `legal-contract-management`: clear ad labelling that the commercial relationship is apparent before the audience engages; content approval rights limited to factual accuracy and compliance; separately priced rights for paid usage, whitelisting and exclusivity with durations; payment model (product, affiliate, flat or hybrid) checked against margin and break-even. Brief the message and mandatory points, not the execution. Attribute with unique links, unique codes and a post-purchase "how did you hear" question, compared with the baseline before the campaign. Archive live posts as compliance evidence, then decide to renew, renegotiate or drop.

## 4. Server-side conversion tracking

1. **Capture** click identifiers and UTM parameters on landing, server-side, and persist them in a first-party store tied to the visitor or session, subject to consent.
2. **Carry across domains** (for example, marketing site to checkout) through the platform's supported cross-domain method or a server-side handoff, not by exposing personal data in URLs.
3. **Store on the order** or lead record: click identifiers, UTMs, consent state and timestamps.
4. **Send events from the server** through a queue with retries, so outages do not lose conversions; include value, currency and order id.
5. **Normalise before hashing** identifiers the platform accepts as hashed: trim whitespace, lowercase, format phone numbers in E.164, and apply any provider-specific email rules; hash with the algorithm the platform specifies (commonly SHA-256). Do not hash fields the platform requires in clear (for example, country code).
6. **Deduplicate:** when the same conversion is sent from browser and server, give both the same event id and event name so the platform can deduplicate; do not send duplicate server events.
7. **Consent and privacy:** send only for users whose consent and jurisdiction permit it; honour withdrawal; document the lawful basis and data-processing terms with each platform; minimise fields.
8. **Monitor coverage:** reconcile platform-reported conversions and the share of orders carrying a click identifier against your own order records, daily; alert on drops. Test with controlled orders before launch, including one outside the attribution window and one refunded.

## 5. Affiliate programmes as a channel

Affiliates are paid per attributed conversion, so they sit between creator partnerships and paid media. Programme design, commission limits and abuse controls are owned by `partnerships-alliances` ([affiliate-programme-design.md](../../partnerships-alliances/references/affiliate-programme-design.md)). From the channel side:

- Report affiliate revenue net of refunds and reversals, and show the new-customer share, not only attributed revenue.
- Check overlap with paid search and other channels: when affiliates win the last click on customers already in checkout, paid and affiliate reports both claim the sale. Use the deduplication rule in the terms and a holdout test for coupon and cashback partners.
- Apply the same disclosure and claim rules as for creators (section 3): affiliates must disclose the commercial relationship and use approved claims only.
- Include affiliate test orders in the conversion tracking tests in section 4.
