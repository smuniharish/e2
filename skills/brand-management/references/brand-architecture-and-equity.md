# Brand architecture and equity

Worksheets and worked examples for the brand-management workflow steps on architecture, naming, measurement, evaluation and valuation. All brands and numbers are fictional.

## 1. Architecture decision worksheet

Answer for each new or acquired offering:

| Question | If yes, lean toward | If no, lean toward |
|---|---|---|
| Does the master brand's promise fit this offering's promise? | Branded house or sub-brand | Endorsed or separate |
| Would the master brand add credibility buyers care about? | Sub-brand or endorsed | Separate |
| Could failure or controversy of this offering harm the master brand? | Endorsed or separate | Branded house acceptable |
| Does it target a conflicting price tier or audience? | Separate (house of brands) | Master brand family |
| Does it have its own strong equity (for example acquired)? | Keep, possibly endorse; research before change | Integrate |
| Can the organisation fund a separate brand to meaningful awareness? | Separate is feasible | Stay under master brand |

Portfolio roles to assign and record: driver (main reason for choice), endorser (adds credibility), strategic (important for future), flanker (defends against a competitor without harming the core), cash cow (maintained with low investment), silver bullet (a sub-brand that changes perceptions of the master brand).

Worked example: a fitness-equipment company launching a low-price range sold through discount retailers. The master brand promises professional-grade quality. Low price tier and different channel conflict with the promise; a quality failure in a cheaper range could damage the master brand; the range needs retail credibility. Decision: endorsed brand ("Stride, by [Master]") at launch, with research after a year to decide whether to strengthen or loosen the endorsement.

## 2. Naming and trademark screening

1. **Criteria**: meaning or tone, length, pronunciation in target languages, distinctiveness from competitors, fit with architecture, extendibility.
2. **Generate**: many candidates across types (descriptive, suggestive, arbitrary, invented, founder or place).
3. **Linguistic and cultural screen** in every target market with native speakers: unwanted meanings, slang, difficult sounds.
4. **Accessibility screen**: easy to read, spell and say; not easily confused with existing words when heard by screen-reader users.
5. **Preliminary knock-out search**: trademark databases in target markets and relevant goods and services classes, business registers, web, app stores, social handles and domains.
6. **Shortlist** three to five names; record any similar marks found.
7. **Counsel clearance**: full availability search and legal opinion per market and class; risk rating.
8. **Consumer check**: memorability and associations with target audience for cleared names.
9. **File and secure**: trademark applications in priority markets, domains and handles, before announcement.
10. **Use correctly**: consistent form, as an adjective with a generic noun where appropriate, guidelines that avoid the mark becoming generic.

Trademark facts to keep in mind (general; jurisdiction-specific; confirm locally):
- Protection is territorial; a registration in one country does not protect elsewhere unless extended through regional or international filing routes.
- Registrations are for specified goods and services classes and are usually renewable indefinitely on periodic renewal.
- Unused marks can become vulnerable to cancellation; marks that become the common name for a product type can lose protection.

## 3. Brand tracker design

| Element | Design choice |
|---|---|
| Sample | Category buyers in target markets, defined by screener; same definition every wave |
| Frequency | Continuous with monthly reporting or periodic waves, based on media activity |
| Core measures | Unaided awareness, aided awareness, associations (battery of attributes), consideration, preference, recent purchase, recommendation |
| Competitors | Same questions for main competitors, randomised order |
| Distinctive assets | Recognition of logo, colour, character or slogan shown without the brand name; correct attribution share |
| Controls | Media exposure, category usage, demographics for weighting |

Association analysis: for each attribute record strength (share associating it with the brand), favourability (importance or valence for buyers) and uniqueness (brand's share versus competitors). Target associations should be important, held strongly and distinctive.

Interpreting changes: aided awareness moves from 34 percent to 38 percent between two independent waves of 1,000 respondents each. The standard error of the difference is about 0.021, giving z of about 1.87 and a two-sided p of about 0.06: not conclusive at the conventional 5 percent level. Report the change with its interval (about plus or minus 4.2 points), look for consistent movement across waves, and check whether sample composition changed. Use `statistical-analysis` for weighted or clustered samples, where uncertainty is larger.

Linking to business: relate tracker measures to sales, price premium, search demand and retention over time; correlations need caution, and causal claims need experiments or modelling (see `marketing-strategy`).

## 4. Non-financial brand evaluation

Assess inputs and outputs with documented criteria and evidence:

| Dimension | Example indicators | Evidence |
|---|---|---|
| Tangible resources | Distribution reach, capacity, facilities | Internal data |
| Quality | Defect rates, certifications, product reviews | Quality system data, reviews |
| Service | Satisfaction, resolution time, complaints | Service data |
| Innovation | Share of revenue from recent offerings, patents | Product data |
| Intangible resources | Culture, heritage, rights portfolio, partnerships | Rights register, audits |
| Outputs | Awareness, perception, loyalty, reputation, price premium | Tracker, market data |

Score each dimension on a defined scale with evidence notes, weight transparently and keep the method stable over time so trends are meaningful. Evaluation guides management; it does not produce a monetary value.

## 5. Monetary valuation - illustration only

Common approaches: income (relief from royalty, price premium, excess earnings), market (comparable transactions), cost (cost to recreate). Valuation must state purpose (for example transaction, licensing, accounting, tax, litigation), basis of value, approach, data, assumptions and sensitivity, and be done or reviewed by a qualified valuer. Accounting and tax rules differ by jurisdiction (jurisdiction-specific; confirm locally). Freshness: brand valuation and evaluation standards are periodically revised; confirm the current editions before relying on them; last reviewed 2026-12.

Relief-from-royalty illustration: the brand is worth the present value of royalties the owner avoids by owning it rather than licensing it.

```python
revenue = [50, 60, 70, 75, 80]        # millions, years 1-5 forecast
royalty, tax, rate, growth = 0.03, 0.25, 0.12, 0.02
after_tax = [r * royalty * (1 - tax) for r in revenue]
pv = sum(a / (1 + rate) ** (i + 1) for i, a in enumerate(after_tax))
terminal = after_tax[-1] * (1 + growth) / (rate - growth)
pv_terminal = terminal / (1 + rate) ** 5
print(round(pv, 3), round(pv_terminal, 3), round(pv + pv_terminal, 2))
# 5.296 10.418 15.71
```

Sensitivity (each varied alone): royalty 2 percent gives about 10.5 M and 4 percent about 21.0 M; discount rate 10 percent gives about 19.8 M and 14 percent about 13.0 M. About two thirds of the value sits in the terminal value. The royalty rate is the most judgemental input: it should come from comparable licence agreements adjusted for brand strength, and the result is only as good as that evidence. Never publish a brand value without the purpose, method and assumptions.

## 6. Governance model

| Element | Content |
|---|---|
| Decision rights | Who approves new brands, names, logo changes, co-branding, sponsorships |
| Guidelines | Strategy summary, identity, voice, accessibility, templates, do and do-not examples |
| Asset library | Single source of approved assets with version control and usage rights |
| Approval workflow | Self-service for templated use; review for new campaigns, partner use and sensitive topics |
| Training | Onboarding for staff and agencies; periodic refreshers |
| Audit | Periodic sample of touchpoints scored for consistency; issues fixed with owners |
| Monitoring | Sentiment, complaints, counterfeit and misuse, domain and social impersonation |
| Escalation | Thresholds for communications, legal and executive involvement |

## 7. Messaging matrix and proof testing

The message house (see `product-marketing`) states one umbrella promise and a few supporting pillars. The messaging matrix turns it into audience-specific messages without changing the promise.

| Audience | Job or pain | Umbrella promise (unchanged) | Pillar used | Audience message | Proof point | Proof status | Owner |
|---|---|---|---|---|---|---|---|
| Finance buyer | Close takes too long | (same for every row) | Accuracy | Close two days sooner | Median close time across named customer cohort, method documented | Verified, dated | Product marketing |
| End user | Repetitive data entry | (same) | Ease | Fewer manual steps per invoice | Task study with n users | Pending - do not publish | Research |

Rules:

1. One row per audience and pillar; the promise column never varies. A row that needs a different promise signals a positioning problem, not a messaging one.
2. Every message names at least one proof point. Proof is evidence the organisation holds before the claim is made: measured data with method, third-party results, verifiable customer outcomes used with permission, or product facts.
3. Proof status is one of verified (with date and source file), pending or rejected. Only verified rows go into live assets.
4. Where a result is not what most customers achieve, the asset states what customers can generally expect; an exceptional customer result is not presented as typical.
5. Quoted customer words are exact; edits may shorten but must not change meaning.
6. Re-test proof when the product, price, audience or market changes, and at least at each brand tracker cycle.

**Should:** test each audience message with members of that audience for comprehension and credibility before scaling spend, and record what was changed as a result.

**Should:** keep the matrix with the voice guidelines so copywriters, sales and support draw from the same approved rows.

## 8. Voice register by social network

The brand voice stays constant; the register (formality, length, humour, use of first person) adapts to each network's norms. Keep a short register table with the voice guidelines:

| Attribute | Professional network | Short-video network | Community forum | Customer-care replies |
| --- | --- | --- | --- | --- |
| Formality | Medium to high | Low to medium | Matches the community | Medium; calm and clear |
| Speaker | Company and named experts | Named people on camera | Named staff, identified as staff | Named agent or team |
| Humour | Sparing | Where it fits the brand | Only when the community uses it | Avoid in complaints |
| Must never | Overclaim, undisclosed sponsorship | Use unlicensed audio or others' content without rights | Post as a customer | Argue publicly or share personal data |

Review the table when a new network is added and after any public incident. Social listening (mentions, sentiment and recurring themes) feeds the brand tracker in section 3; record the listening query with each result so changes in the query are not mistaken for changes in perception. Platform choice and cadence belong to `digital-marketing` ([organic-social-strategy.md](../../digital-marketing/references/organic-social-strategy.md)).
