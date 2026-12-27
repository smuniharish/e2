# Evidence model

Evidence labels describe the *kind* of support behind a recommendation. They are not a single quality score and do not make a recommendation universally applicable.

| Label | Meaning | Typical sources | Required caveat |
|---|---|---|---|
| E1 — Standard/specification | Published normative requirements or technical specifications | ISO, IEC, W3C, IETF, NIST publications, OWASP ASVS | State edition, scope, conformance status and jurisdiction where relevant |
| E2 — Established industry practice | Repeatedly documented operational methods or frameworks | Google SRE, AWS/Google Well-Architected, Microsoft SDL | Adoption does not prove universal superiority |
| E3 — Empirical/production evidence | Controlled study, benchmark, incident analysis or measured production outcome | Peer-reviewed studies, reproducible benchmarks, measured production analyses | State population, workload, method, date, conflicts of interest, development exposure and limitations |
| E4 — Expert recommendation | Reasoned guidance from a recognized practitioner/researcher | Books, papers, talks and engineering essays | Treat as a heuristic; seek counterexamples |
| E5 — Hypothesis/experimental | Proposed practice without sufficient validation | Internal proposal or new technique | Must be tested before being promoted as established guidance |

## Evidence record requirements

For each source-backed principle, capture:
- Stable source ID and canonical URL.
- Publisher/author and source category.
- Title, publication/update date when known, and access date.
- Relevant domains and exact claim supported.
- Evidence label and why it applies.
- Scope, assumptions, limitations and counterexamples.
- License/redistribution status; linking is not permission to copy.
- Review status and next review date where practical.

## Evidence and rule strength

Each core practice in a skill is marked with the strength of the evidence behind it. E1 becomes **Must**, E2–E3 become **Should**, and E4–E5 become **Consider**. A practice is only upgraded to a stronger label when stronger evidence is added to its source record, never for emphasis. `AGENT_OPERATING_PROTOCOL.md` section 8 defines how agents apply each strength.

## Evidence classes

The E-label describes strength of support. The evidence class describes what kind of authority a source has, and `source-types.json` assigns one to every registry type:

| Class | What it can support |
|---|---|
| legal-regulatory | Obligations within the stated jurisdiction and effective dates. Applicability and interpretation need qualified legal review. |
| normative-standard | Requirements when the standard has been adopted or is contractually required, for the cited edition. |
| official-technical-documentation | Product behaviour for the documented version. |
| professional-guidance | Recognised practice from professional bodies; strong defaults, not law. |
| empirical-research | Findings within the studied population and method. |
| vendor-recommendation | Advice from a vendor about its own or adjacent products. Never a universal requirement. |
| community-practice | Common practice and public skill libraries. Discovery and heuristics only. |
| e2-recommendation | E2's own engineering judgement, which must state its rationale. |

## Claim-level traceability

`claims.jsonl` records significant recommendations, not every sentence. Each claim lists one or more sources with the exact document, version (required for version-sensitive sources), section where available and access date, plus its class, strength, applicability, limitations, confidence and verification status. Conflicting claims must name each other and record a resolution or an escalation under `AGENT_OPERATING_PROTOCOL.md` section 11. Superseded claims name their replacement. Legal claims always require qualified human review. A **Must** claim is rejected unless it is verified and backed by a legal, normative or versioned official source.

## Freshness is not reachability

A URL that returns 200 may still describe an old edition, and a timeout says nothing about content. `source-freshness.json` records the version actually reviewed and its lifecycle state: discovered, inspected, version-recorded, monitored, change-detected, impact-assessed, review-assigned, update-approved or retired. When `e2 check-freshness --network` reports `changed`, a person assesses the impact on the skills that cite the source and records the decision. `unknown` (network failure, rate limit, authentication, edition without machine-readable version) is reported as uncertainty, not as a failure or a change.

## Avoid evidence inflation

- A company blog is not automatically empirical evidence.
- A production case study is evidence of an outcome in one context, not a universal causal law.
- A standard defines requirements or methods; it may not establish the best implementation for every context.
- A benchmark is only meaningful with workload, environment, methodology and repeatability details.
- Popularity, stars, downloads and endorsements are not proof of technical quality.
- Absence of a known defect is not proof of correctness.

## Applying conflicting sources

Prefer the source most directly applicable to the requirement and domain. Check publication date and current edition. Distinguish normative requirements from advice. If evidence conflicts, record the disagreement and use a task-specific experiment, domain expert or formal risk assessment rather than silently choosing the most convenient claim.
