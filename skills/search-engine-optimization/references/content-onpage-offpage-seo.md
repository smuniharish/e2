# Content, on-page and off-page SEO

Workflows for choosing queries, optimising individual pages, briefing new content from results-page evidence and earning links. They extend the intent map in the main skill; editorial production belongs to `content-marketing`. Search behaviour and result layouts change; check the engine's current documentation and re-date any results-page snapshot before relying on it. Last reviewed 2027-01.

## 1. Keyword research: seed expansion and prioritisation

### Seed expansion
Start from how customers describe the problem, not from a tool's suggestions alone:
- **Customer language:** support tickets, sales call notes, reviews, community threads, on-site search logs and interview transcripts. Keep the exact phrasing.
- **Modifier matrix:** combine core topics with modifiers for intent (how to, best, vs, alternative, price, near me), audience (for beginners, for teams), attribute (free, open source, enterprise) and format (template, checklist, calculator).
- **Engine suggestions:** autocomplete, related searches and related questions shown on results pages for each seed; record the date and locale because they vary.
- **Competitor page-type gaps:** list the page types competitors rank with (comparison pages, templates, glossaries, tools, integration pages) that the site lacks.
- **Console data:** queries already producing impressions for the site, especially those with impressions but few clicks.

### Clustering with a results-overlap test
Group candidate queries by task, then confirm with results overlap: if two queries share several of the same top organic URLs on the same date and locale, treat them as one cluster served by one primary page. Low overlap suggests separate intents and separate pages. Record the overlap threshold used; it is a working rule, not an engine rule. Each cluster maps to exactly one primary page in the intent map; flag any cluster where two site pages compete.

### Prioritisation scoring
Score each cluster on:
| Factor | Evidence | Note |
|---|---|---|
| Business value | Conversion fit, margin, strategic priority | Agreed with the decision owner |
| Demand | Tool volume as a range, or console impressions | Label volume tiers as ESTIMATE when no tool data is available |
| Achievability | Difficulty relative to the site's current authority and topical coverage | Discount difficulty scores from tools by how the site's pages compare with ranking pages, not in absolute terms |
| Click potential | Share of the results page taken by answer boxes, AI summaries, ads, local packs, video or shopping units | Reduce expected clicks where the answer is shown directly on the results page |
| Effort | New page, rewrite or small edit | Include review and design time |

**Quick wins:** pages already ranking just off the first page for a valuable cluster, or with high impressions and low click-through, usually justify on-page work before new content.

### Roadmap and backlog
Plan only as many clusters as the team can produce and maintain at the agreed quality per cycle. Keep a rejects and backlog log with the reason (no business value, intent mismatch, results dominated by page types the site cannot credibly produce, cannibalisation, capacity) so decisions are not re-litigated.

## 2. On-page optimisation checklist
Work one page at a time against its assigned primary cluster:
1. **Intent match:** the page type and format match what the results page rewards for the query (guide, comparison, tool, category, product). If not, change the page type or reassign the query.
2. **Title element:** unique, descriptive and concise; a brand name once at the start or end if used; no repeated keywords or boilerplate that varies by one word. Treat it as click-through copy; engines may rewrite title links from other page text, so the main visible heading should agree with it.
3. **Main heading:** one clearly dominant visible title that states what the page delivers. Heading hierarchy and descriptive link text for accessibility belong to `accessibility-engineering`; apply them rather than re-specifying.
4. **Snippet copy:** a meta description that summarises the page's specific value; it influences clicks, not ranking, and may be replaced by page text.
5. **Subtopic coverage:** compare the page with the top-ranking pages for the cluster and list subtopics, questions and entities users need that the page misses. Add them only where they serve the task.
6. **Internal links:** link to the page from relevant pages with descriptive, contextual anchor text; fix orphan pages; make sure the page links onward to the next useful step.
7. **Media:** meaningful images with descriptive file names and alternative text (as specified by `accessibility-engineering`), sized to avoid layout shift.
8. **Freshness:** refresh when facts, prices, screenshots or recommendations have changed. **Should:** change a visible "updated" date only when the content has substantively changed; date bumps without real changes mislead readers.

Report findings as an impact-ordered table in which every issue has a concrete replacement:

| Priority | Element | Current | Proposed | Reason | Evidence |
|---|---|---|---|---|---|

State that changes take effect only after recrawl and reprocessing, which can take days to weeks, and make no ranking promises.

## 3. Results-page analysis for content briefs
Before briefing a new page, analyse the live results page for the primary query in the target locale and device:
1. **Snapshot:** record date, locale, device and whether the analysis used live results or a tool export. If no live data was available, label the brief "built without live results data".
2. **Per result:** page type, publisher type (brand, publisher, forum, marketplace, government), depth and format, freshness, and the result features present (answer box, related questions, AI summary, video, images, local pack).
3. **Format decision:** let the dominant ranking page types set the format. If they are types the site cannot credibly produce (for example, a forum or marketplace dominated query), kill or park the query.
4. **Go / no-go gates:** page type achievable; site authority plausibly competitive; no existing page already serving the intent (cannibalisation); business value agreed. Fail any gate and the brief stops with a recorded reason.
5. **Mandatory sections:** subtopics that appear across most top results become required sections; prune anything only one result covers unless it is the planned angle.
6. **Information gain:** choose an angle the current results lack, from the taxonomy: original data, recency, audience fit, format, first-hand experience, completeness. State the evidence the page will contribute.
7. **Entity coverage:** list the people, products, standards and concepts a knowledgeable reader expects, and how the page will define or link them.
8. **Answer targeting:** where an answer box or related-questions feature appears, provide a concise direct answer near the top and clear question-style subheadings, without degrading the rest of the page.
9. **Shelf life:** state when the snapshot should be re-checked (for example before publication and at the next refresh).

## 4. Earned-link workflow
Links that are bought, exchanged at scale, automated or required as a condition of a deal are link spam under search spam policies. Paid or sponsored placements are acceptable only when qualified with `rel="sponsored"` or `rel="nofollow"` so that they pass no ranking credit.

1. **Linkable asset first.** Do not start outreach until a page deserves citation: original data or research, a useful tool or template, an authoritative reference, or expert commentary. Outreach for an ordinary product page is rarely appropriate.
2. **Prospect sources:**
   - Sites that link to several competitors' equivalent resources.
   - Curated resource pages on the topic.
   - Unlinked brand mentions (ask for a link where it helps readers).
   - Broken-link replacement, where the site's asset genuinely replaces a dead resource.
   - Journalists and publishers covering the topic, offered data-led stories (coordinate with `corporate-communications`).
3. **Prospect quality rubric:** topical relevance, real audience and editorial standards, links that appear editorially placed. **Automatic rejects:** price lists for guest posts or links, sites that are part of link networks or publish large volumes of off-topic guest posts, sudden traffic collapses suggesting penalties, and pages that exist only to sell links.
4. **Payment requests:** if a prospect asks for payment for a followed link, decline and remove them from the list; a sponsored placement is a separate, labelled advertising decision.
5. **Anchor text:** let publishers choose natural anchors (brand, URL, descriptive phrases). Never script exact-match commercial anchors.
6. **Verification:** after a link goes live, check it resolves, points to the intended URL and carries the expected `rel` attributes; re-check periodically and record losses.
7. **Reporting:** report against target-page outcomes (referral traffic, rankings and conversions for the linked asset and the pages it supports), not link counts.
8. **Pacing:** grow at a pace consistent with the site's history and the asset's genuine appeal; sudden bursts from unrelated sites are a risk signal.

## 5. Acceptance checks
- Seed list shows sources, including customer language; volume tiers labelled as estimates where applicable.
- Every cluster maps to one primary page; overlap evidence and threshold recorded.
- Priority scores include achievability relative to the site and click-loss adjustments.
- On-page findings are impact-ordered with replacements; accessibility items referenced, not duplicated.
- Briefs carry a dated results-page snapshot, go/no-go outcome, information-gain angle and entity list.
- Link prospects pass the rubric; no paid, exchanged or scripted-anchor links; live links verified.
