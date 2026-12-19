# Source review and maintenance policy

## Admission criteria

Add a source when it provides one or more of: normative requirements, technical specifications, reproducible research, documented production practice, foundational research, or a reasoned practitioner method relevant to a skill. Prefer primary sources and stable canonical URLs.

## Required metadata

Each record must have a stable ID, title, publisher/author, source type, evidence class, relevant domains, canonical URL, redistribution status and a caveat. Add publication/version/access dates when known. Do not invent missing metadata.

## Evidence assignment

- E1: formal standard or specification. Record edition and scope where available.
- E2: established industry framework or practice. Do not infer universal effectiveness from adoption.
- E3: empirical study, benchmark, incident analysis or measured production outcome. Record population, workload, method and limitations.
- E4: expert recommendation or foundational practitioner heuristic without universal empirical proof.
- E5: experimental hypothesis awaiting validation.

A source can support different claims at different strengths. Assign the class to the specific claim, not to the prestige of the publisher.

## Review lifecycle

1. Verify the canonical URL and source identity.
2. Check whether a newer edition, erratum or replacement exists.
3. Confirm license and redistribution status before copying any content.
4. Record which exact skill/principle the source supports and the relevant caveat.
5. Review at least annually for standards and product documentation, and sooner when a material update is announced.
6. Mark superseded records and retain historical provenance rather than silently changing what an old decision cited.
7. Remove a source only when it is irrelevant, inaccessible with no stable replacement, materially misleading or legally unsuitable; record the reason.

## Link checking

The default repository validator checks syntax and metadata without network access. Network link checks are intentionally separate because URLs can rate-limit, block automation or require authentication. A failed automated HTTP check is not proof a source is invalid; triage manually.

## Licensing

`link_only` means this repository references a source but does not reproduce its content. `inspect_per_file` and `inspect_license` mean license review is required before adaptation. Never assume GitHub availability implies permission to copy.


## Public skill libraries and reusable instructions

When reviewing third-party Agent Skills or prompt libraries:

1. Inspect the repository-level and file-level license before copying or adapting any content. If the license is absent, ambiguous or incompatible, use the source only as a discovery pointer and do not reproduce its text or assets.
2. Preserve required copyright and license notices for any permitted third-party reuse. Keep third-party material distinguishable from original repository content.
3. Review the full skill, scripts, references and linked assets for vendor/product assumptions, unsafe tool instructions, prompt injection, data exfiltration, excessive permissions, stale APIs and hidden side effects.
4. Separate a skill's procedural usefulness from evidence that it improves outcomes. Stars, downloads, authorship, professional branding and a permissive license are not empirical effectiveness evidence.
5. Prefer original, technology-neutral synthesis when a source is tightly coupled to one ERP, cloud, CRM, organization-size tier or vendor workflow. Preserve the source link and explain why its content was not imported verbatim.
6. Map recommendations to authoritative standards, official documentation, professional frameworks or empirical evidence where available. Mark unsupported heuristics as heuristics and test them before treating them as defaults.
7. Record provenance, license status, scope, evidence class, limitations, last review date and the skill mappings in the source registry.
