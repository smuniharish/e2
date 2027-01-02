# Editorial operations

Templates, decision tables and measurement definitions for running a content programme. Adapt field names to the CMS and project tools in use.

## 1. Content brief template

| Field | What to write | Example |
|---|---|---|
| Working title | Outcome-led, specific | "How to size a heat pump for an older house - worked example" |
| Audience | Segment, role, prior knowledge | Homeowners with pre-1980 houses, no engineering background |
| Task and stage | What the reader is trying to do; journey stage | Decide whether a heat pump is viable; consideration |
| Promise | What the reader can do after reading | Estimate heat demand and shortlist pump capacity ranges |
| Information gain | What is new versus existing resources | Installer field data from 40 retrofits (with permission); worked calculation |
| Outline | Headings in order, with the answer first | Summary; inputs needed; step-by-step estimate; when to call a professional; FAQs |
| Evidence required | Data, experts, permissions | Installer interview; anonymised retrofit dataset; product spec sheets |
| Claims needing substantiation | Comparative or performance claims | "Typical running-cost range" - must cite dataset and conditions |
| Disclosure | Sponsorship, affiliate links, author relationship | Author is employed by the company; no affiliate links |
| Call to action | Next step appropriate to stage | Download sizing worksheet; book a survey |
| Accessibility | Media needs | Alt text for diagrams; captions for video; accessible worksheet |
| Distribution | Channels and adaptations | Newsletter feature; installer partner newsletter; social summary thread |
| Success measure and window | Objective-specific | Worksheet downloads leading to survey bookings within 60 days |
| Owner and review date | Accountable person and next check | Content lead; review in 6 months or when tariffs change |

## 2. Claim-source matrix

| # | Claim as written | Type | Source (primary) | Source date | Verified by | Status | Notes |
|---|---|---|---|---|---|---|---|
| 1 | "Most retrofits in our sample needed a 6-9 kW unit" | First-party data | Installer dataset export, n=40 | 2026-10 | Analyst | Verified | State sample and conditions in text |
| 2 | "Heat pumps are three times as efficient as gas boilers" | Comparative performance | Manufacturer test data | - | - | Rejected | Conditions-dependent; rewrite as a range with conditions and source |
| 3 | Quote from customer | Testimonial | Signed permission form | 2026-11 | Marketing ops | Verified | Exact wording approved |

Claim types that always need substantiation before publication: numbers, comparisons with competitors or alternatives, "best", "first", "only", "guaranteed", environmental or health benefits, savings and results, and any testimonial or review. Rejected claims are removed or rewritten, never published "pending".

## 3. Content audit decision table

Collect per URL: primary task or intent, traffic and engagement, conversions or assisted conversions, inbound links, accuracy status, last substantive update, owner, overlap with other assets.

| Accuracy | Serves a needed task? | Overlaps another asset? | Performance | Decision |
|---|---|---|---|---|
| Accurate | Yes | No | Any | **Keep**; schedule review |
| Outdated | Yes | No | Any | **Update** with real changes and an update note |
| Any | Yes | Yes | Weaker of the two | **Consolidate** into the stronger asset; permanent redirect |
| Accurate | No (obsolete product, past event) | - | Has links or traffic | **Redirect** to closest relevant asset, or keep as clearly labelled archive |
| Any | No | - | No links, no traffic | **Remove** (404/410) and record why |
| Inaccurate in a way that could harm readers | Any | Any | Any | **Unpublish or correct immediately**; then decide |

Do not delete content that has a legal, regulatory, accessibility-statement or support purpose solely because traffic is low.

## 4. Review RACI

| Step | Responsible | Accountable | Consulted | Informed |
|---|---|---|---|---|
| Brief | Content strategist | Content lead | Product, sales, support | SEO |
| Draft | Writer | Content lead | Subject-matter expert | - |
| Accuracy review | Subject-matter expert | Content lead | - | Writer |
| Fact check | Editor or fact-checker | Content lead | Sources | - |
| Legal or compliance review | Legal reviewer | Legal | Writer, product | Content lead |
| Accessibility review | Editor | Content lead | Accessibility specialist | - |
| Publish and metadata | Content operations | Content lead | SEO | Distribution owners |
| Refresh or retire | Asset owner | Content lead | SEO, analytics | Stakeholders |

Triggers for mandatory legal or compliance review: comparisons naming competitors; health, financial, legal or safety advice; environmental claims; children as audience; endorsements, influencers or affiliate arrangements; personal data or customer identities; regulated products.

## 5. Disclosure checks

Before publication, answer:
1. Did anyone outside the editorial team pay for, supply or approve this content? If yes, label it as sponsored or partner content at the start, not only in a footer.
2. Does the author or any quoted person have a material connection (employment, payment, free product, commission) not obvious to readers? If yes, disclose it next to the endorsement or quote.
3. Do links earn commission? If yes, disclose before the first such link.
4. Are reviews or testimonials genuine, unedited in meaning, and representative of typical results? If results are atypical, say so.
5. Was the content substantially generated with AI? Follow the organisation's policy and any applicable platform or legal requirement on labelling.

Rules on wording, placement and labelling of advertising differ between jurisdictions and platforms (jurisdiction-specific; confirm locally).

## 6. Measurement framework

Pick metrics by objective, define each one, and choose a review window before publication.

| Objective | Leading indicators | Outcome metrics | Caveats |
|---|---|---|---|
| Awareness and reach in a new audience | Impressions and non-brand search clicks to the cluster; new visitors from target segments | Branded search growth; direct traffic trend | Correlational; many confounders |
| Education and evaluation | Engaged sessions; scroll or read-through on long guides; tool or template use | Return visits; progression to product or pricing pages | Scroll depth and time-on-page are noisy proxies, not comprehension |
| Lead and pipeline contribution | Subscriptions; content downloads with consent | Content-touched opportunities; conversion rate of content-engaged leads versus comparable leads | Multi-touch attribution is model-dependent; report as contribution, not causation |
| Customer adoption and support | Help-article views from product; search success on help centre | Ticket deflection (contact rate per active customer); feature adoption | Requires clean product and support data joins |
| Retention and loyalty | Newsletter open and click trends (with privacy-related open-tracking limits) | Retention of engaged versus comparable customers | Selection bias: engaged customers differ before engagement |

Good practice:
- Compare like with like (same segment, same period) and use holdouts for newsletters or nurture where feasible to estimate incremental effect.
- Treat email open rates as unreliable because some mail clients preload images; prefer clicks and downstream actions.
- Report ranges and sample sizes; avoid declaring winners from small differences.
- Record annotations for publication, refresh, distribution pushes and seasonal events so later trends can be interpreted.

## 7. Content governance fields (CMS)

Required on every asset: owner, content type, audience segment, journey stage, primary task, publication date, last substantive update, next review date, sources file link, permissions file link, disclosure type (none, sponsored, affiliate, employee, partner), accessibility checked (yes/no, date), lifecycle status (draft, in review, published, scheduled for refresh, archived, retired).

Automate: review-date reminders to owners; reports of assets past review date; broken-link checks; alerts when a referenced product, price or policy changes.

## 8. Repurposing for social networks

Organic social platform choice and cadence are set in `digital-marketing` ([organic-social-strategy.md](../../digital-marketing/references/organic-social-strategy.md)). Editorial operations make that cadence sustainable:

- **Capacity first:** plan social output from production hours available divided by hours per piece; record the result in the calendar instead of an aspirational frequency.
- **One source, several native pieces:** from each substantial asset (article, report, webinar), plan derived pieces per chosen network (short video, carousel, thread, quote card), each adapted to the network's format and voice rather than cross-posted unchanged.
- **Brief each derived piece** with its own hook, claim sources (from the claim-source matrix) and disclosure type.
- **Search-driven versus feed-driven:** schedule evergreen, question-answering pieces for search-driven networks and timely pieces for feed-driven ones; give evergreen pieces a review date like other assets.
- **Buffer:** keep a small stock of approved posts so absences do not break cadence.
- **Record results by format** so format decisions rest on enough posts, not one or two.
