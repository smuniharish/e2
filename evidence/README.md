# Evidence and research library

The evidence library separates source records from our interpretations and operational instructions.

## Files

- `source-registry.yaml` — canonical source metadata, evidence category, domains, URL, redistribution status and caveats.
- `skill-source-map.yaml` — source IDs connected to each skill.
- `source-types.json` ? maps each registry `type` to one of eight evidence classes (legal-regulatory, normative-standard, official-technical-documentation, professional-guidance, empirical-research, vendor-recommendation, community-practice, e2-recommendation).
- `claims.jsonl` ? claim-level traceability for significant recommendations: sources with exact document, version, section and access date; class; strength; verification; conflicts and supersession; human review and review dates. Checked by `e2 validate claims`.
- `source-freshness.json` ? source lifecycle state and stable version metadata (commit SHA, release, edition, ETag, content hash). `e2 validate freshness` checks it offline; `e2 check-freshness --network` compares it with live sources and never edits records.
- `third-party-sources.yaml` ? licence, licence evidence, inspected material and integrated skills for each third-party source.
- `external-audit/` ? per-file inspection records for external skill repositories, with commit, inventory, depth, decision and rationale. `external-coverage-matrix.json` is generated from them by `e2 build-coverage-matrix` and checked by `e2 validate external`.
- `expert-reviews.json` ? independent expert review states for priority domains. No review has yet been performed.
- `EVIDENCE_MODEL.md` — evidence classification and anti-inflation policy.
- `source-review-policy.md` — source curation, versioning and retirement procedure.
- `e2 check-sources` (`cargo run -- check-sources`) — offline URL metadata validation and optional remote reachability checks.
- `architecture-tradeoffs.md` — architecture evaluation method.
- `performance-methodology.md` — baseline/profile/optimize/measure process.
- `secure-development-baseline.md` — lifecycle security checklist.
- `ai-agent-safety.md` — agent threat and control guidance.
- `distributed-systems-checklist.md` — distributed correctness questions.
- `ai-evaluation-methodology.md` — controlled skill evaluation design.
- `api-design-checklist.md` — API contract and security checklist.
- `data-and-ml-lifecycle.md` — data and ML lifecycle controls.
- `agent-compatibility.md` — compatibility levels and installation procedure.
- `business-skill-evaluation.md` — controlled business-agent evaluation methodology informed by public benchmark practices, including task fixtures, ground truth, repetitions, frozen scorers and process-state testing.
- `third-party-skill-library-review.md` — public skill-library license and suitability review.
- `business-domain-coverage.md` — enterprise-wide crosswalk to APQC's 13 cross-industry process categories, including vertical-industry and jurisdictional boundaries.
- `systems-engineering-method.md` — lifecycle, traceability and verification/validation.
- `hardware-robotics-manufacturing.md` — physical design, control and production considerations.
- `human-factors-method.md` — user/task analysis and safe human-system interaction.
- `network-and-cryptography.md` — network design and cryptographic engineering considerations.

## Important distinction

The registry is a curated research index, not an exhaustive literature review or a certification database. A source's presence does not mean every recommendation in it is adopted. The skill text is our original synthesis and must preserve the source's scope and limitations. Business sources include APQC, SBA, AMA, Google Search Central, ISO, COSO, IFRS, ICAI, CIPD, SHRM, GS1, GRI, OECD, ASQ, IIA, IIBA and ACT. The source registry distinguishes standards and official guidance from practitioner repositories; a public skill repository is not treated as proof of effectiveness.
