# Personas and ideal customer profiles

A single workflow for building persona and ideal-customer-profile (ICP) artefacts that separate evidence from assumption. Use it when a segment, message, channel or sales-qualification decision depends on who the customer is. Last reviewed 2027-01.

## 1. Separate the two artefacts
| Artefact | Unit | Answers | Typical fields |
|---|---|---|---|
| ICP (company or household profile) | Account, organisation or household | Which accounts are worth pursuing and serving? | Industry or category, size band, geography, technology or asset base, trigger events, budget ownership, disqualifiers |
| Persona (person-level) | Role or individual in the buying or using unit | How does this person decide, and what do they need to hear? | Role in decision (user, buyer, approver, blocker), jobs and desired outcomes, current workaround, switching triggers and anxieties, evaluation criteria, information sources, vocabulary |

Keep them in separate documents linked by the buying-unit map. A persona without an ICP invites messaging to people who cannot buy; an ICP without personas gives targeting with nothing to say.

## 2. Evidence tagging per field
**Should:** Tag every attribute in a persona or ICP with its evidence status, confidence and last-validated date; an attribute without research evidence is labelled HYPOTHESIS, not written as fact.

Field record format:
```
Attribute: Primary switching trigger
Value: Month-end close takes more than five days after an acquisition
Status: EVIDENCE | HYPOTHESIS
Evidence: interviews P03, P07, P11 (3 of 9 finance leads); CRM win notes Q3 (6 of 14 won deals)
Confidence: medium (consistent across interviews, small base, one region)
Last validated: 2026-11-20
Would change if: fewer than a third of next 10 switch interviews mention close time
```
Rules:
- Evidence means a traceable source: coded interview IDs, survey tables with bases, CRM or product-usage queries, win/loss records. Internal opinion, workshop output and analyst stereotypes are hypotheses until tested.
- State counts with their denominator, not "most customers".
- Set a review interval (for example each planning cycle) and downgrade attributes whose last-validated date has expired.
- Do not invent names, photos, ages or personal details to make a persona vivid; decorative fiction gets mistaken for data. If a name helps recall, use a role label.

## 3. Interview mix
Recruit across outcomes, not only happy customers:
- Recent buyers (decision within the last few months, while the switch is remembered).
- Churned or downgraded customers.
- Near-miss buyers: evaluated and chose a competitor, the status quo or an in-house workaround.
- Non-buying influencers and users inside customer accounts.
Use switch or jobs-to-be-done interviews focused on the timeline of the last real decision; stop per segment at saturation and record the evidence (see [survey and sampling](survey-and-sampling.md#8-design-choice-rules)). Early problem and solution validation belongs to `product-discovery`.

## 4. ICP scorecard and back-test
1. Draft 5 to 8 firmographic, technographic or behavioural criteria with weights and explicit disqualifiers.
2. Score the existing customer base, then compare the top and bottom groups by a value outcome agreed in advance (retention, expansion, margin, time to value, support cost).
3. Keep criteria that separate best from worst customers; drop or reweight those that do not. Report the back-test table with counts.
4. Check the scorecard on lost deals and churned accounts: a high-scoring account that churned is a signal to revisit criteria.
5. Record data sources and coverage for each criterion; a criterion that cannot be observed before the sale cannot be used for targeting.

Small customer bases give unstable back-tests; report counts and treat the scorecard as provisional until it predicts outcomes on new accounts.

## 5. Anti-persona and disqualifiers
Write an explicit anti-persona: who looks like a fit but consistently fails (poor retention, high support cost, unmet requirements, misuse). For each, record:
- Pre-sale signals observable in discovery or intake data.
- One filtering question that separates them early, phrased neutrally.
- The evidence behind the exclusion (accounts, outcomes, dates).
Review anti-personas for unlawful or unfair exclusion; a disqualifier must relate to fit, not to protected characteristics.

## 6. Activation map
Connect each validated persona to its use:

| Persona | Top job or trigger (evidence status) | Message angle | Proof to show | Channel and moment | Targeting attributes | Owner |
|---|---|---|---|---|---|---|

Only EVIDENCE-tagged attributes should drive spend at scale; HYPOTHESIS attributes go into small tests with a stated success metric. Positioning and messaging work belongs to `product-marketing`; segment and channel choice to `marketing-strategy`; prospecting execution to `sales-development`.

## 7. Acceptance checks
- ICP and persona are separate, linked artefacts.
- Every attribute shows status, source, confidence and last-validated date; no untagged claims.
- Interview sample includes churned and near-miss buyers, or the gap is stated.
- ICP back-test table reported with counts and outcome definition.
- Anti-persona has pre-sale signals, a filtering question and a fairness review.
- Activation map uses evidence-tagged attributes for scaled decisions.
