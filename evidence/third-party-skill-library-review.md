# Third-party skill library review

## Why this review exists

This repository is intended to be usable across multiple coding and professional agents. Public Agent Skill repositories are useful for discovering missing workstreams and comparing instructional patterns, but publication, permissive licensing, stars or downloads do not prove that a skill produces better results. Every imported or adapted skill would still require license review, security review, source validation and agent evaluation.

## ERP•AI / erphq/skills

- Repository: https://github.com/erphq/skills
- License: MIT (repository license was inspected during this review).
- Repository README reports 251 `SKILL.md` files, including 181 department skills.
- Representative department workflows inspected: period close, payroll, ticket lifecycle, demand planning, project planning and procurement.
- Useful discovery: the library exposes granular work such as close operations, payroll, ticket handling, demand planning and project planning, not only broad department labels. This review directly informed the addition of process-level skills such as accounts payable/receivable, general-ledger close, billing, inventory, warehouse, logistics, production planning, ticket lifecycle, escalations, SLAs, onboarding, leave/attendance, performance, commissions, CPQ, territory planning, portfolio/resource management, project billing, subcontractors and records management.
- Reuse decision: **not copied wholesale**. Many inspected instructions are tightly coupled to ERP•AI products, a particular ERP/CRM stack, catalog templates, or organization-size tiers. Importing them as canonical, vendor-neutral skills would introduce irrelevant product assumptions and potentially unsafe operational instructions. This repository instead contains original, technology-neutral workflows mapped to professional frameworks and standards. The source repository remains linked as discovery material.
- Evidence limitation: the repository is a practitioner skill collection. No controlled benchmark or independent validation was found in the reviewed material that would justify calling its skills empirically proven.

## astDeniss/business-skills

- Repository: https://github.com/astDeniss/business-skills
- Review purpose: discover possible business, marketing, sales and customer-success coverage.
- Reuse decision: no explicit license file was identified in the review performed. Therefore no text, assets or derivative content were copied or adapted. The repository is retained only as a discovery pointer in the source registry.
- Evidence limitation: no effectiveness claim is made for the repository or its skills.

## Reuse and evidence rules

1. A permissive license grants reuse rights subject to its conditions; it does not prove content quality or suitability.
2. Copy only when license and attribution obligations are clear, content is relevant, and the copied artifact is preserved with its notices.
3. Prefer original synthesis when source instructions are product-specific, jurisdiction-specific, organization-size-specific or inconsistent with this repository's safety and governance model.
4. Map domain recommendations to primary standards, official documentation, government guidance, professional frameworks or empirical studies where available.
5. Distinguish formal requirements and standards from professional guidance, practitioner playbooks and untested heuristics.
6. Evaluate the resulting skill with real agent runs before claiming effectiveness.

## Related sources

- APQC Cross-Industry Process Classification Framework v8.0: https://www.apqc.org/resource-library/resource-listing/apqc-process-classification-framework-pcf-cross-industry-excel-12
- Source metadata and caveats: [`source-registry.yaml`](source-registry.yaml)
- Enterprise process coverage: [`business-domain-coverage.md`](business-domain-coverage.md)
- Reuse requirements: [`source-review-policy.md`](source-review-policy.md)
