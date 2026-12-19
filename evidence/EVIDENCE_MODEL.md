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

## Avoid evidence inflation

- A company blog is not automatically empirical evidence.
- A production case study is evidence of an outcome in one context, not a universal causal law.
- A standard defines requirements or methods; it may not establish the best implementation for every context.
- A benchmark is only meaningful with workload, environment, methodology and repeatability details.
- Popularity, stars, downloads and endorsements are not proof of technical quality.
- Absence of a known defect is not proof of correctness.

## Applying conflicting sources

Prefer the source most directly applicable to the requirement and domain. Check publication date and current edition. Distinguish normative requirements from advice. If evidence conflicts, record the disagreement and use a task-specific experiment, domain expert or formal risk assessment rather than silently choosing the most convenient claim.
