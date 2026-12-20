# Pipeline stages and CRM standards

Use this reference to write stage definitions, specify the CRM data model and enforce data hygiene. All thresholds below are illustrative defaults to be replaced with the organisation's own history and policy.

## 1. Stage definition template

Write one row per stage per sales motion. Exit evidence must be something a reviewer can see in the record (a dated meeting, a document, a named contact role), not a seller's opinion.

| Stage | Buyer milestone | Exit evidence required to advance | Required fields before exit | Age alert |
|---|---|---|---|---|
| 1 Qualify | Buyer acknowledges a problem worth exploring | First meeting held; problem statement recorded; account matches target segment | Account, primary contact, source, segment, problem summary | Above won-deal p80 for this stage |
| 2 Discover | Buyer shares requirements and decision process | Decision process and economic buyer identified; success criteria written | Contact roles (economic buyer, champion), decision date, budget status | Above p80 |
| 3 Solution | Buyer validates fit | Demo or proof-of-concept success criteria met or waived in writing; technical risks logged | Products on opportunity, estimated amount, competitor | Above p80 |
| 4 Proposal | Buyer reviews commercial offer | Approved quote issued from the quoting system; mutual close plan agreed | Primary quote id, quote expiry, close plan dates | Above p80 |
| 5 Negotiate | Buyer negotiates terms | Legal or procurement engaged; open issues list maintained | Redline status, approvals pending, expected signature date | Above p80 |
| 6 Closed won | Contract signed | Signed order form or contract attached; booking validated by order management | Signed date, contract term, booking amount, legal entity | n/a |
| 6 Closed lost | Buyer chose another path | Lost reason from controlled list; competitor if known | Lost reason, lost-to, notes | n/a |

Rules:
- Stage and forecast category are separate fields. Stage is evidence-based; category is a judgement owned by seller and manager.
- An opportunity can only move backwards with a reason code; backward moves are counted in reporting.
- Reopening a closed opportunity requires manager approval and creates an audit entry; prefer a new opportunity for a genuinely new buying cycle.
- Renewal and expansion motions get their own stage sets when buyer milestones differ (for example, renewal notice, usage review, renewal quote, signed).

## 2. Core CRM data model

| Object | Purpose | Key relationships | Key rules |
|---|---|---|---|
| Account | Legal or buying entity | Parent account (hierarchy), owner, territory | One record per legal entity; hierarchy reflects ultimate parent; segment derived from rules, not typed |
| Contact | Person at an account | Account; contact roles on opportunities | Consent and lawful-basis fields; no personal data beyond business need |
| Lead | Unqualified interest | Converts to contact, account, opportunity | Conversion preserves source and campaign attribution |
| Opportunity | A specific buying decision | Account, owner, stage history, line items, primary quote | One opportunity per buying decision; amount derived from line items or primary quote |
| Opportunity line item | Products and quantities | Price book entry, product | Price book and currency match opportunity |
| Quote | Priced offer | Opportunity; quote lines | Only one primary quote; approvals recorded (see `quoting-and-cpq`) |
| Contract or order | Commercial commitment | Account, opportunity, quote | Created from accepted quote without retyping |
| Activity | Meetings, calls, emails | Contact, opportunity | Logged automatically where possible |
| Forecast submission | Dated commit by owner | User, period, category totals | Immutable once submitted; revisions are new rows |

Keep currency, amount type (one-time, recurring annualised, total contract value) and booking date as explicit fields; never infer recurring value from a total contract value field.

## 3. Validation rules (examples)

| Rule | Type | Rationale |
|---|---|---|
| Close date cannot be in the past for open opportunities | Hard | Stale dates corrupt period forecasts |
| Amount must equal the sum of line items, or primary quote total, within rounding | Hard | Prevents typed amounts drifting from priced reality |
| Stage 4 or later requires a primary quote id | Hard | Links pipeline to an approved price |
| Closed lost requires a lost reason from the picklist | Hard | Enables loss analysis |
| Economic buyer contact role required to exit stage 2 | Soft warning, hard at stage 4 | Seller may not know early; must know before proposal |
| Close date change of more than one period requires a reason | Hard | Enables slippage analysis |
| Owner must be an active user assigned to the account's territory, or a recorded exception | Hard | Prevents orphaned and conflicting ownership |

## 4. Duplicate management

1. Define match keys per object: accounts by normalised legal name plus country plus registration or tax identifier where lawfully held, or website domain; contacts by normalised email.
2. Block exact duplicates at entry; warn on fuzzy matches above an agreed similarity threshold and route to a data steward.
3. Merge with a survivorship rule per field (most recent verified, system of record wins, or non-null wins) and keep the merged record identifiers for audit.
4. After merges, re-run territory assignment and check open opportunities and commission credit for double counting.

## 5. Data-quality scorecard

| Metric | Formula | Notes |
|---|---|---|
| Completeness | records with all stage-required fields / records in that stage | Measure per stage and segment |
| Validity | records passing format and reference checks / records checked | Picklists, currencies, dates, country codes |
| Duplicate rate | suspected duplicate records / total records | Track after each merge campaign |
| Stale rate | open opportunities past close date or past age alert / open opportunities | Primary hygiene signal for forecasts |
| Correction latency | median days from defect detection to fix | Shows whether ownership works |
| Amount integrity | opportunities where amount differs from line items or primary quote / opportunities at stage 4 or later | Should trend to zero |

Report these monthly with owners. When a metric is persistently poor, fix the process cause (unclear definition, missing integration, field nobody needs) rather than mandating more manual entry.

## 6. Calibrating stage probabilities

1. Take opportunities created in a closed cohort window long enough to resolve (for example, four to six quarters ago for a two-quarter cycle).
2. For each stage s, count opportunities that ever reached s (n_s) and those that later closed won (w_s). Calibrated probability p_s = w_s / n_s.
3. Segment by motion and deal size when outcomes differ; merge segments when n_s is too small to be stable and show n_s beside every probability.
4. Refresh quarterly; investigate if p_s moves sharply, which often signals a definition change rather than a behaviour change.

Example: 240 opportunities reached Proposal in the cohort and 108 closed won, so p_Proposal = 0.45.

## 7. Change control for definitions

- Keep a versioned definitions register: stage text, exit evidence, required fields, probability, effective date, approver.
- Announce changes before the effective date, train managers, and annotate dashboards at the break point.
- Where possible re-map history to the new definition; otherwise report old and new series separately for at least one full cycle.
