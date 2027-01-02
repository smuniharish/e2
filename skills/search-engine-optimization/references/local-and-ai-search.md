# Local and AI search

Guidance for local search visibility and for visibility in AI-generated search answers and assistants. Both areas change quickly; confirm against the current documentation of each engine or assistant before acting, and date every observation. Last reviewed 2027-01.

## 1. Local search

### Ranking factors and diagnosis order
Major engines describe local results as driven mainly by **relevance** (how well a listing matches the search), **distance** (how far the searcher or the searched location is from the business) and **prominence** (how well known the business is, drawing on links, articles, reviews and ratings). Paying the engine does not improve local ranking. Diagnose in that order:
1. Relevance: is the listing complete and categorised correctly for the query?
2. Distance: is the business simply too far from where the searches happen? This cannot be optimised; do not fake locations to fix it.
3. Prominence: reviews, local links and mentions, and the organic strength of the location page.

### Business listing hygiene
- Use the business's real-world name as shown on signage and stationery; no keywords, locations or taglines added to the name.
- Choose the most specific primary category and the fewest additional categories that describe the core business.
- One listing per business location. Only create listings for locations staffed and open to customers during stated hours; mailboxes and unstaffed virtual offices are not eligible under the engine's guidelines.
- Service-area businesses that visit customers set a service area and do not display an address they do not serve customers from.
- Keep hours (including holidays), phone, website, attributes and photos accurate; verify the listing.

### Name, address and phone consistency
Keep the business name, address and phone number identical across the website, listings, directories and data aggregators. When details change (move, rebrand, new number):
1. Correct the upstream sources first: the primary listing, the website and the data aggregators or major directories that feed others.
2. Then correct downstream directories.
3. Mark old locations as moved or closed rather than leaving stale duplicate listings; request merges of duplicates.

### Reviews programme
Review platforms prohibit incentives for reviews (payment, discounts, free goods), selectively soliciting only happy customers ("review gating"), discouraging negative reviews, and reviews from employees or other conflicts of interest.
- **Should:** Ask all customers for reviews in the same way, at a steady pace, without incentives or suggested content.
- Respond to reviews, positive and negative, promptly and courteously; do not disclose personal or confidential information in replies.
- Move complaints to a private channel to resolve them; avoid admitting legal liability in public replies and route legal threats to counsel.
- Report reviews that violate policy through the platform; never post fake reviews, including on competitors.

### Location pages
Create a page per genuine location with content specific to it: address, hours, local contact, directions, staff, services actually offered there, local reviews or case studies, and local business structured data matching the listing. City pages that differ only by the place name, for areas with no presence, are doorway pages under spam policies (see [Technical SEO patterns](technical-seo-patterns.md) and the main skill's spam-policy concept).

### Local links and measurement
- Earn local links through genuine community activity: local associations and chambers, sponsorships of local events, local press, supplier and partner pages. Apply the rubric in [Content, on-page and off-page SEO](content-onpage-offpage-seo.md#4-earned-link-workflow).
- Local rankings vary with the searcher's location. Measure from several points across the service area (a grid of locations) rather than one position, and report the distribution, not a single rank.

## 2. AI search features and assistants

### What the engines document
Google states that its AI features (AI Overviews, AI Mode) are rooted in its core ranking systems, that a page must be indexed and eligible to show a snippet to be used, and that optimising for these features is still search engine optimisation. It states that no special markup, AI-specific text files or rewriting into chunks is needed, that structured data is not required for AI features, and that creating pages for many query variations to manipulate results is scaled content abuse. Other assistants publish their own crawler and eligibility rules; read them separately.

### Crawler access decisions
Crawler tokens separate purposes, and each must be decided on its own:
| Purpose | Examples (check current docs) | Effect of disallowing |
|---|---|---|
| Search indexing | `Googlebot`, `bingbot` | Removes content from search, including AI features built on search |
| Assistant search answers | `OAI-SearchBot` | The site is not shown in that assistant's search answers (may still appear as navigational links) |
| Model training and non-search grounding | `GPTBot`, `Google-Extended` (a control token, not a separate crawler) | Signals that content should not be used for training or, for Google-Extended, grounding outside Search; does not affect Search inclusion or ranking |

Google manages use of content for grounding in its Search AI features through a Search Console control rather than robots.txt, and has announced intended support for a shared machine-readable training-preference signal in early 2027; check its status before relying on it.

Decision procedure:
1. List the crawlers seen in server logs; verify claimed bots by published IP ranges or reverse DNS, since user-agent strings can be spoofed.
2. For each purpose, record the business decision (visibility, licensing, load, legal position) and the owner who approved it.
3. Implement per-token robots.txt groups, test them, and record the date; some operators state a delay before changes take effect.
4. Remember robots.txt is a request honoured by compliant crawlers, not access control; protect content that must not be fetched with authentication.
5. Disallowing training does not stop others from quoting or linking to the content, and the site may still be mentioned from third-party sources.

### Answer-first content structure
The same practices that help readers help extraction: state the direct answer or conclusion early, then the supporting detail; use descriptive headings that match the questions users ask; keep key facts (prices, specifications, dates) in text rather than only in images; cite sources and show authorship and update dates; keep the page indexable and snippet-eligible.

### Citation monitoring
- Use the engine's own reporting where it exists (for example, Search Console reporting on AI feature performance) as the primary evidence.
- For assistants without reporting, sample a fixed, dated set of representative prompts per topic, record whether and how the site is cited and which competitors appear, and repeat on a schedule. Treat results as a small, noisy sample: answers vary by run, account, location and model version.
- Track referral traffic from assistants in analytics separately; attribution is incomplete.

### Evidence limits on AEO and GEO tactics
Claims that specific formatting, keyword density for AI, prompt-injection-style text, mass question pages, AI-specific files or paid mentions improve AI visibility are largely unproven and some are spam. **Should:** Label any AI-visibility tactic with its evidence source (engine documentation, controlled test with stated method, or vendor or practitioner claim) and do not recommend tactics that conflict with spam policies or whose only support is vendor claims.

## 3. llms.txt and AI-oriented manifests

### What it is
llms.txt is a community proposal (first published September 2024) for a Markdown file at `/llms.txt` that gives a short summary of a site or project and curated links to Markdown versions of key pages, intended for language models and agents at inference time. The proposal also describes linking Markdown versions with `rel="alternate" type="text/markdown"`.

### Evidence on adoption
- Proponent sources claim wide adoption and tool support; these are the proposer's own claims.
- Google states that its Search does not use llms.txt and that creating one neither helps nor harms Search; it is fine to create for other services.
- Some documentation platforms and developer tools publish and consume these files (for example, API documentation sites linking their llms.txt index); consumption by major assistants for ranking or citation is not documented.
Treat llms.txt as optional developer-experience infrastructure, not an SEO or AI-visibility lever.

### When to bother
Worth it for developer documentation, APIs, SDKs and open-source projects whose users point coding agents at the docs, or where a customer explicitly asks for it. Not worth it as a traffic tactic for marketing sites, and never as a substitute for crawlable, indexable pages.

### Format and file selection
```markdown
# Project Name

> One-paragraph summary: what it is, who it is for, current major version.

Key constraints or notes an agent must know (supported versions, deprecations).

## Docs
- [Quickstart](https://example.com/docs/quickstart.md): install and first call
- [API reference](https://example.com/docs/api.md): endpoints, auth, errors

## Optional
- [Changelog](https://example.com/changelog.md): release history
```
Select files by task value: getting started, core concepts, API or configuration reference, migration guides and known limitations. Exclude marketing pages, duplicated or superseded versions, private or internal material and anything not public. Keep the "Optional" section for material an agent can skip when context is short.

### Link validation and currency
- Validate every link in CI: HTTP 200, correct content type, no redirect chains, Markdown versions in sync with HTML pages.
- Generate the file from the documentation source or navigation manifest rather than by hand, so it updates with each release.
- Update on each release: version numbers, new and removed pages, deprecations. Record the generation date in the file or its headers.
- Review ownership and a freshness check in the docs release checklist; knowledge-base governance belongs to `knowledge-management`.

## 4. Acceptance checks
- Local: diagnosis ordered relevance, distance, prominence; listing hygiene and NAP consistency checked; review programme has no incentives or gating; location pages are genuinely local; rank measured across the service area.
- AI: crawler decisions recorded per purpose with owner and date; content answer-first and indexable; citation monitoring method and sample stated; each tactic labelled with its evidence.
- llms.txt: built only where justified; links validated in CI; regenerated on release.
