# Migration, web collection and query cost guards

Three pipeline situations not covered by routine ingestion: one-off system migrations, collecting data from third-party websites, and guarding warehouse query cost before execution.

## 1. Data migration strategy

The record-level procedure (inventory, profile, map, trial load, reconcile, cutover, archive) is in `customer-onboarding` (Onboarding plan and go-live readiness, section 3), and records-specific controls (holds, integrity evidence, metadata, validation checklist) are in `document-record-management` (Legal hold and migration controls, sections 6-7). Use those; this section adds the strategy decisions around them.

### Big-bang or phased
| Factor | Favours big-bang (single cutover) | Favours phased (waves) |
|---|---|---|
| Data volume and load time | fits in an acceptable freeze window | too large for one window |
| Coupling | objects tightly linked across the whole dataset | separable by business unit, region, product or customer cohort |
| Dual running | running two systems in parallel is impractical | temporary synchronisation or routing between old and new is feasible |
| Risk tolerance | failure can be rolled back quickly to the source | failure must be contained to a subset |
| Team capacity | one concentrated effort is possible | effort must be spread over time |

**Should:** Prefer phased migration where the data can be partitioned, because each wave is smaller, lessons carry into the next wave and risk is contained; accept the cost of temporary synchronisation and clear ownership of which system is authoritative for each record during the transition.

Wave plan fields: wave, scope (objects, partitions), dependencies on earlier waves, authoritative system before and after, freeze window, reconciliation owner, go/no-go date.

### Historical versus open-item data
- Migrate open items (open orders, unpaid invoices, active contracts, live cases) in full with their current state.
- For history, choose per object: migrate in full, migrate summarised balances with an opening-balance entry, or archive read-only with a retrieval route. Decide from legal retention, reporting needs and the cost of mapping old formats.
- Record the decision and cut-off date per object; reconcile opening balances in the target to closing balances in the source at the cut-off.

### Cutover timeline and rollback triggers
| Time | Activity | Owner | Go/no-go evidence |
|---|---|---|---|
| T-14 days | final trial load and full reconciliation | migration lead | reconciliation signed |
| T-2 days | change freeze on source structures; communications sent | product owner | freeze confirmed |
| T-0 start | source set read-only; final extract; backup taken | operations | backup verified restorable |
| T-0 load | load, reconcile counts and control totals | migration lead | reconciliation within tolerance |
| T-0 end | smoke tests by business users; go-live decision | business owner | sign-off |
| T+1 to T+n | hypercare; source kept read-only | support | defect trend |

**Should:** Agree rollback triggers before cutover, for example: reconciliation differences above the agreed tolerance, a failed critical smoke test, or load not complete by a fixed time that still leaves room to revert within the window. Name who decides, and keep the source read-only and restorable until the rollback point has passed.

## 2. Collecting data from third-party websites

- **Should:** Check the site's terms, content licence and any API offered before crawling; an official API or data licence is preferred to scraping.
- **Should:** Honour the Robots Exclusion Protocol as a crawler: fetch `/robots.txt` and apply the most specific (longest) matching allow or disallow rule for your user-agent group; follow up to five redirects for the file; treat a 4xx response as no restrictions, but treat a server or network error as full disallow; re-fetch at least daily. Robots rules are a request about crawling, not permission to reuse content and not an access control.
- **Should:** Never bypass CAPTCHAs, logins, paywalls, rate limits or other access controls, and do not disguise the crawler's identity; escalate to legal review if access seems to require it.
- Identify the crawler with a descriptive user-agent and contact point; set a politeness budget (concurrent connections and requests per second per host) and back off on errors or 429 responses.
- Screen for personal data before storage: collect only fields needed for the stated purpose, and route any personal data through `privacy-engineering` for lawful basis, minimisation and retention.
- Record provenance per record: source URL, fetch time, robots decision, terms version reviewed and the parser version.

## 3. Query cost guards before execution

- **Should:** Estimate cost before running ad hoc or new production queries against pay-per-scan warehouses: use the engine's dry-run or explain facility to get bytes or resources to be processed and treat the estimate as an upper bound rather than exact.
- **Should:** Set hard caps in production pipelines: a per-query maximum bytes billed (or equivalent), so an unexpectedly large scan fails without charge instead of running, and a per-project or per-user daily quota.
- Require partition filters on large partitioned tables, and select only needed columns; a row `LIMIT` does not reduce bytes scanned in columnar engines.
- For backfills and loops, multiply the single-interval estimate by the number of intervals before approval (see Orchestration and backfills), and fail the job if the cumulative estimate exceeds the approved budget.
