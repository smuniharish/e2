# Claim verification

A procedure for checking one deliverable (report, brief, answer, code review, analysis) claim by claim before it is relied on. It applies to any author and is essential for AI-produced work, which can state fabricated facts and citations fluently.

## 1. Procedure

1. **Extract claims.** List each statement that could be true or false: facts, numbers, dates, quotations, citations, legal or regulatory statements, version-specific technical behaviour, causal claims and recommendations that depend on them. Give each an ID.
2. **Check internal consistency.** Numbers that should add up do; the same entity has the same name, date and value throughout; conclusions follow from the stated evidence.
3. **Rank by risk.** Verify high-risk categories (section 2) first and always.
4. **Confirm against a primary source.** For each claim, find the original: statute or regulator text, court record, official statistics release, standard, vendor documentation for the stated version, peer-reviewed paper, or the organisation's own system of record. A secondary summary is not confirmation.
5. **Record the result** in the status table (section 4) with the source, locator (page, section, line) and date accessed.
6. **Fix or flag.** Correct wrong claims, remove unsupported ones, or keep them with an explicit "unverified" label and the reason. Never silently drop a caveat that changes the conclusion.

## 2. High-risk claim categories

| Category | Typical failure | Check |
|---|---|---|
| Legal citations and case law | Cited cases, sections or quotes that do not exist or say something else | Open the cited text in an official or court source and confirm the quoted passage |
| Statistics and figures | Numbers without source, wrong denominator, outdated year | Trace to the original release; confirm definition, date and population |
| Regulatory applicability | Wrong jurisdiction, repealed or not-yet-in-force rules | Confirm jurisdiction, current version and effective date |
| Version-specific technical claims | Flags, APIs or defaults from another version | Check documentation for the exact version in use, or run it |
| Quotations and attributions | Paraphrase presented as a quote; wrong speaker | Find the original wording and context |
| Safety, medical and financial advice | Overconfident or generalised guidance | Route to a qualified human reviewer |

## 3. Red flags

- A citation that cannot be found in the stated source or any authoritative index.
- A precise statistic with no source, or a source that does not contain it.
- A fact that was true once but may have changed (prices, office holders, versions, laws, rankings).
- Identical or near-identical wording across supposedly independent sources.
- Sources that are circular (the claim's only support cites the claim's author).
- Confident language about something the author could not have observed.

## 4. Verification status format

| ID | Claim (short) | Category | Status | Source and locator | Accessed | Note |
|---|---|---|---|---|---|---|
| C1 | Rule X applies from 1 March | Regulatory | Verified | Official journal, article 12 | 2027-01-02 | |
| C2 | 38% of users churn in month one | Statistic | Contradicted | Internal dashboard shows 21% | 2027-01-02 | Corrected |
| C3 | Library Y supports option Z | Technical | Unverifiable | Docs for the installed version do not mention Z | 2027-01-02 | Test before relying |

Status values: **verified**, **partly verified** (say which part), **contradicted**, **unverifiable** (say what was searched), **not checked** (say why). Report the counts of each status with the deliverable.

**Should:** never present an unverifiable or not-checked claim as fact; label it in the deliverable itself, not only in the log.

**Should:** for claims carrying legal, safety or financial consequences that remain unverifiable, obtain a qualified human decision before the deliverable is used.
