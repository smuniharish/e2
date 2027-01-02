# Positioning and claims

Templates and a worked example for the product-marketing workflow steps on positioning, message house, claim substantiation, enablement and win/loss. The product and all evidence below are fictional.

## 1. Positioning canvas - worked example

Product: scheduling software for independent physiotherapy clinics.

| Element | Content | Evidence |
|---|---|---|
| Competitive alternatives | Paper diary plus phone; generic calendar apps; large practice-management suites; doing nothing about no-shows | 14 customer interviews; win/loss notes from last two quarters |
| Differentiated capabilities | Two-way text rescheduling without login; waitlist auto-fill of cancelled slots; setup in one afternoon without IT | Product demo verified by engineering; setup time measured in pilot |
| Value | Fewer empty slots; less reception time on phone; no IT project | Pilot clinics' before-and-after booking data (with permission) |
| Best-fit segment | Independent clinics with 2-8 practitioners, no dedicated IT, high share of repeat appointments | Highest win rate and fastest activation in pilot |
| Market category | Appointment scheduling for small clinics (sub-category of practice software) | Buyers search and compare in this frame |
| Relevant trends | Patients expect to self-serve changes by text | Interview evidence; treat as context, not a claim |

Positioning statement: For independent physiotherapy clinics without IT staff who lose income to empty slots, [Product] is appointment scheduling software that fills cancelled slots automatically and lets patients reschedule by text. Unlike large practice-management suites, it is set up in an afternoon and needs no training for patients.

Test with: 5 sales and success staff (can they repeat it accurately?) and 5-8 target buyers (do they recognise the problem, believe the difference, and know who it is for?).

## 2. Message house

| Layer | Content |
|---|---|
| Core message | Keep your diary full without living on the phone |
| Pillar 1: fill gaps | Waitlist auto-fill offers cancelled slots to waiting patients by text. Proof: pilot booking data; demo |
| Pillar 2: patients self-serve | Patients reschedule by replying to a text; no app or login. Proof: usability test results; demo |
| Pillar 3: running today | Afternoon setup, import from spreadsheet. Proof: measured pilot setup times; onboarding checklist |
| Role variants | Owner: income and utilisation. Reception: fewer calls. Practitioner: fewer gaps |
| Not saying | "Best", "number one", guaranteed outcomes, any clinical outcome claims |

## 3. Claim substantiation matrix

| Claim type | Example | Minimum evidence (illustrative) | Review |
|---|---|---|---|
| Objective performance | "Setup in one afternoon" | Measured times across a representative set of real setups; state conditions (spreadsheet import, up to N practitioners) | Product, legal |
| Quantified outcome | "Pilot clinics filled more cancelled slots" | Before-and-after data with method, sample, period; no implication of typicality unless supported | Analytics, legal |
| Comparative (named) | "Faster to set up than Suite X" | Like-for-like test on current versions, same conditions, documented and reproducible; date of test | Legal mandatory |
| Comparative (own earlier version) | "Twice as fast as our previous release" | Benchmark of both versions under the same workload; state workload | Engineering, legal |
| Superlative | "The leading scheduler for clinics" | Defined, verifiable market measure from a credible source, current; otherwise do not use | Legal mandatory |
| Testimonial | Quote from a clinic owner | Genuine, verifiable, current, permission in writing, disclose any incentive or relationship | Legal, privacy |
| Environmental or health | "Paperless and greener" | Specific, life-cycle-relevant evidence; avoid vague general claims | Legal and specialist mandatory |
| Security or compliance | "Certified secure" | Name the actual certification, scope and validity date | Security, legal |

Principles behind the matrix:
- Evidence must exist before the claim is published, and be of the level the wording implies ("studies show" implies studies; "up to" requires that the maximum is achievable by a meaningful share, not one outlier).
- Conditions and limitations that would change a buyer's understanding must be stated clearly and near the claim.
- Comparisons must compare like with like, be based on verifiable facts, be current and must not denigrate or imitate a competitor's identity.
- Claim rules vary by country and sector (jurisdiction-specific; confirm locally); regulated sectors (health, finance, food, children) usually have extra requirements.

## 4. Comparative-claim checklist

1. Is the competitor or version identified clearly, and is the comparison like-for-like (edition, configuration, price tier, date)?
2. Is every compared fact verifiable by a third party, with the test method and date recorded?
3. Is the selection of attributes fair, or does it omit attributes where we lose and which matter to the buyer?
4. Does the language avoid disparaging the competitor or its customers?
5. Does it avoid using the competitor's trademarks or trade dress beyond identification?
6. Is there a review date tied to competitor release cycles?
7. Has legal approved it for each market and channel where it will run?

## 5. Battlecard template

| Section | Guidance |
|---|---|
| Header | Competitor, segment, last verified date, owner |
| When you meet them | Deal signals that indicate this competitor |
| How they win | Their genuine strengths, stated honestly |
| How we win | Our differentiated value for the best-fit segment, with proof |
| Landmines | Questions that surface our strengths early ("How do patients change appointments today?") |
| Traps to avoid | Areas where we are weaker; how to reframe on outcomes without misleading |
| Objection handling | Objection, response, proof asset |
| Proof | Approved case studies, tests, demos |
| Do not say | Unverified claims, disparagement, rumours about the competitor |

Source every competitive fact with a date and how it was obtained (public website, own trial under normal terms, analyst report, customer interview). Never include information obtained by misrepresentation or from confidential documents.

## 6. Win/loss interview guide (30 minutes)

Who: decision makers from deals closed (won, lost, no decision) in roughly the last one to three months; interviewer ideally not the account's salesperson.

1. Introduction and consent; explain the purpose is learning, not re-selling.
2. Trigger: what made you look for a solution, and when?
3. Process: who was involved, what alternatives did you consider, how did you evaluate?
4. Criteria: what mattered most, and how did each option perform on it?
5. Decision: what was the deciding factor? What nearly changed your mind?
6. Our performance: messaging clarity, demo, pricing, sales experience, proof.
7. Advice: what should we change?

Analysis: code reasons into a consistent taxonomy (product fit, price and value, perceived risk, sales experience, relationship, timing, no decision); report counts by segment and competitor; separate stated reasons from observed patterns in CRM data. Feed findings to product, sales and positioning reviews quarterly.

## 7. Message testing

- Comprehension: ask target buyers to explain in their own words what the product does and for whom after reading the message for a short time.
- Relevance: "How closely does this describe a problem you have?" with a balanced scale.
- Believability: "What would you need to see to believe this?" reveals needed proof.
- Compare variants monadically (each respondent sees one) to avoid order effects; use `market-research` for sample design and `statistical-analysis` for differences.
- Live tests (landing pages, ads) measure behaviour but are confounded by audience and placement; keep the audience constant across variants.

## 8. Developer audience positioning and launch

When the buyer or user is a developer (APIs, SDKs, plug-ins), positioning must survive technical scrutiny. Ecosystem programme design is in `partnerships-alliances` ([developer-ecosystem-programme.md](../../partnerships-alliances/references/developer-ecosystem-programme.md)).

- **Lead with the job and the proof:** what a developer can build, how fast, and a runnable example; avoid adjectives such as "easy" or "powerful" unless backed by a measured time to first successful call.
- **Claims developers check:** performance, limits, pricing, supported languages and compatibility claims must match the documentation and be tested; treat them as claims in the substantiation matrix (section 3).
- **Launch package:** quick start tested on a clean machine, reference documentation, sample applications, changelog and migration notes, pricing and rate limits, support routes, and known limitations stated plainly.
- **Channels:** documentation and search, technical blog posts with working code, community forums, conference talks and partner integrations; paid social rarely convinces developers on its own.
- **Measure** stage conversion (sign-up to first successful call to production) rather than sign-ups, page views or stars, which are vanity metrics on their own.
