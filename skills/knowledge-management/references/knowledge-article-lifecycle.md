# Knowledge article lifecycle

Operational rules for creating, validating, publishing, maintaining and retiring knowledge content. Adapt state names and thresholds to the organization's tools.

## 1. Roles and rights

| Role | Responsibilities | Typical rights |
|---|---|---|
| Contributor (anyone who solves problems) | Searches first, captures new knowledge in drafts, reuses and flags or fixes articles | Create drafts; edit not-validated content; flag |
| Validated contributor | Demonstrated quality in a domain through sampled reviews | Validate and edit internal content in the domain |
| Publisher | Trusted for external audiences | Publish to customers or public help centre |
| Knowledge coach | Reviews samples, coaches contributors, grants rights | Review all states in domain |
| Domain knowledge owner | Accountable for content health, structure and priorities | Archive, merge, approve structure changes |
| Knowledge programme lead | Strategy, metrics, tooling, governance forum | Administrative |

Grant rights based on sampled quality (for example a set number of consecutive articles meeting the quality checklist), not seniority. Remove rights through coaching when quality slips.

## 2. States and transitions

| State | Meaning | Who can see | Moves to |
|---|---|---|---|
| Work in progress | Captured problem, solution unknown or incomplete | Internal | Not validated (when solved) |
| Not validated | Solution worked once; confidence limited | Internal, often only the team | Validated (on reuse or review) |
| Validated | Confirmed by a validated contributor | Internal | Published, archived |
| Published | Approved for external audiences | Customers or public | Validated (withdraw), archived |
| Archived | No longer valid or superseded | Owners; excluded from default search and AI indexes | Deleted per retention rules |

Each transition is logged with who and when. Archive with a redirect to the replacement where one exists.

## 3. Templates by content type

**Troubleshooting (problem-solution) article**
- Title: the problem in the user's words, with the visible symptom or error text.
- Issue: what the user sees or wants, in their words.
- Environment: product, version, platform, configuration where the issue applies.
- Resolution: numbered steps.
- Cause: why it happens (optional for customers, useful internally).
- Related: links, ticket count, owner, review date.

**How-to guide**
- Title: "How to <achieve goal>".
- Preconditions and audience.
- Steps, each a single action with expected result.
- Verification step: how to confirm success.
- Troubleshooting links for common failures.

**Tutorial**
- Learning objective and time required.
- Fully guided path with a guaranteed outcome; no choices or digressions.
- Checkpoints where the learner sees progress.

**Reference**
- Structured, complete and consistent facts (parameters, limits, codes, fields).
- Mirrors the structure of the thing described; no instructions or opinions.
- Generated from source systems where possible to avoid drift.

**Explanation**
- Context, reasoning, design choices, alternatives and trade-offs.
- Links to how-to and reference pages rather than embedding steps.

**Runbook (operational how-to)**
- Trigger condition and alert links.
- Impact and urgency guidance.
- Diagnostic steps with commands and expected outputs.
- Mitigation and rollback steps.
- Escalation contacts and when to escalate.
- Last exercised date and owner.

**Decision record**
- Context, decision, options considered, consequences, status, date, deciders.

## 4. Quality checklist (used for sampling and rights)

1. Title in user language; findable with likely search terms.
2. One content type and one topic.
3. Environment or applicability stated.
4. Steps accurate, complete and testable; commands copy-pasteable.
5. No secrets, credentials or unnecessary personal data.
6. Links work and point to canonical sources; no duplicate of an existing article.
7. Metadata complete: owner, state, audience, sensitivity, review date.
8. Plain, concise language; acronyms explained once.

Score sampled articles against the checklist; report the share meeting all items as a content quality index per contributor and domain.

## 5. Capture in the flow of work

- When a ticket or incident starts, search the knowledge base using the requester's words.
- If a relevant article exists: use it, link it to the ticket, and fix or flag anything inaccurate.
- If none exists: create a work-in-progress article immediately using the requester's description, then complete it when solved.
- At resolution: confirm the article reflects what worked; link it.
- For incidents, convert post-incident learnings into runbook updates with an owner and due date.

## 6. Review triggers

| Trigger | Action |
|---|---|
| Product or system release affecting the topic | Owner reviews linked articles before or at release |
| Flag raised by a user or agent | Owner or validated contributor resolves within a target time |
| Low helpfulness rating or high exit-to-ticket rate | Review and rewrite |
| Incident where the article was wrong or missing | Update within the post-incident action plan |
| Policy or regulatory change | Policy owner identifies affected articles |
| Scheduled age threshold (for example 12 months without reuse or review) | Review, revalidate or archive |

Articles that are reused frequently are reviewed continually by their users; scheduled reviews matter most for rarely used but critical content.

## 7. Health metrics

| Metric | Definition | Use |
|---|---|---|
| Link rate | Share of resolved tickets linked to an article | Adoption in workflow |
| Reuse rate | Share of linked tickets that reuse an existing article versus creating a new one | Maturity of the base |
| Self-service success | Share of self-service sessions not followed by a ticket within a set period | Customer value (proxy) |
| Zero-result searches | Share of searches with no results | Gaps |
| Search exit to ticket | Share of searches followed by ticket creation | Findability or quality issues |
| Flag backlog age | Median age of open flags | Responsiveness |
| Stale share | Share of articles past review date | Content health |
| Orphan share | Share without active owner | Governance |
| Content quality index | From sampling against checklist | Quality |

Avoid incentives based on article counts; they produce duplicates and low-value content.

## 8. Retirement

1. Identify candidates: superseded product versions, no reuse within a set period, persistent flags, duplicate content.
2. Owner confirms; merge useful parts into the canonical article.
3. Archive with redirect; remove from default search and AI indexes.
4. Retain or delete archived content according to record retention rules (see `document-record-management`).

Archiving is reversible (restore the state and re-index); deletion is not. For bulk retirement or migration, export the affected set with metadata first, run it on a sample domain, check that redirects resolve and that top-demand searches still return validated articles, and only then proceed; if search success drops, restore from the export. Content under legal hold or with evidential value is never deleted by the knowledge owner.

## 9. Tacit knowledge transfer

- Maintain an expert directory by topic with backup experts.
- Identify single points of knowledge failure (critical knowledge held by one person) through interviews and incident history.
- Use pairing, shadowing, recorded walkthroughs and structured debriefs before role changes or departures.
- Convert recurring expert explanations into explanation and how-to content.
- Run communities of practice with a clear purpose, facilitator and cadence.
