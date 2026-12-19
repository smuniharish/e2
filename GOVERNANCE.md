# Project governance

## Purpose and authority

This repository is a reusable professional operating framework and skill library. It is not a certification body, legal opinion, regulated professional service, safety case, or substitute for accountable human decision-makers. The project maintainer owns releases and repository-level decisions. Domain contributors may propose changes; expertise claims must be supported by verifiable qualifications, accountable review, or clearly stated limitations.

## Decision classes

- **Editorial**: wording, examples and navigation that do not change normative guidance. Maintainer review is sufficient.
- **Operational**: workflow, skill selection, acceptance criteria, exporter behavior or evaluation changes. Require tests and review by someone other than the author where practical.
- **High-impact**: legal, tax, accounting, investment, employment, privacy, security, safety-critical, medical, regulated or other consequential guidance. Require a named qualified domain reviewer, jurisdiction/sector scope, primary-source review and explicit human approval boundaries. If that review is unavailable, label the material provisional and do not present it as authoritative.
- **Breaking**: skill name/path, frontmatter contract, exporter output, evaluation schema or operating-protocol changes that can disrupt downstream adopters. Require migration notes and a major-version decision.

## Skill lifecycle

1. **Proposed** — problem, intended users, boundaries and evidence needs are stated.
2. **Draft** — workflow, decisions, failure modes, verification and expected outputs are written.
3. **Reviewed** — source/licence review, specialist review proportional to risk, and evaluation scenarios are complete.
4. **Accepted** — automated validation passes and maintainer accepts the change.
5. **Monitored** — source freshness, user-reported defects and agent compatibility are reviewed.
6. **Deprecated/retired** — replacement path, reason, affected versions and removal date are documented. Never silently repurpose a stable skill name for a different capability.

## Versioning and compatibility

Use semantic versioning for published releases:

- **MAJOR**: incompatible skill metadata, directory, adapter, exporter, schema or protocol changes.
- **MINOR**: backward-compatible skills, domains, evidence, templates or capabilities.
- **PATCH**: backward-compatible corrections, clarifications and defect fixes.

The root `VERSION`, README and changelog must agree. A release must identify compatibility changes, source updates, known limitations and validation results. Do not call a release `1.0` merely because the inventory is large; use the release gates in `RELEASE_CHECKLIST.md`.

## Evidence and source governance

- Prefer primary standards, official product documentation, original research and transparent empirical studies.
- Record scope, edition/date, evidence class, caveat, canonical URL, licensing/redistribution status and skill mappings.
- Separate normative requirements, empirical findings, industry practice, expert judgment and hypotheses.
- A source's authority does not make every recommendation universally applicable. A citation does not prove skill effectiveness.
- Recheck sources when a change depends on current product behavior, regulation, standard edition or jurisdiction.
- Do not reproduce copyrighted text beyond permitted quotation. A public URL or permissive repository license is not blanket permission for all included assets.

## Multi-agent and human accountability

The operating protocol may recommend specialist agents and structured delegation; it cannot force a host agent to spawn agents or override host/system policies. The lead agent remains accountable for integration, conflict resolution and final verification. High-impact decisions require a named human owner with authority to approve or reject the outcome. Delegation does not transfer organizational accountability.

## Security, privacy and incident handling

Follow `SECURITY.md`. Do not commit secrets, private user data, customer records, credentials, proprietary source material or sensitive evaluation artifacts. Report suspected vulnerabilities privately. Revoke exposed credentials at their issuer; deleting a commit does not make a leaked credential safe. Preserve minimal incident evidence without retaining unnecessary personal data.

## Contributions and conflicts

Contributors must disclose relevant affiliations, commercial interests and source relationships when they could reasonably affect a recommendation. Reviews should distinguish factual defects, policy disagreements and preference differences. Resolve substantive disagreement by documenting assumptions, evidence, scope and tradeoffs—not by presenting consensus as proof.

## Sector and jurisdiction extensions

Keep the core library technology-neutral and cross-sector where possible. Add vertical or jurisdiction-specific material as separately scoped extensions with their own sources, reviewer requirements, applicability matrix, exclusions and maintenance owner. See `templates/SECTOR_EXTENSION.md`. Never imply that generic coverage is certification or regulatory compliance.
