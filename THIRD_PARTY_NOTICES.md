# Third-party notices

E2's own material is licensed under Apache-2.0 (see [LICENSE](LICENSE) and [NOTICE](NOTICE)).

## What E2 takes from third-party sources

E2's skills, reference files, evaluation scenarios, playbooks and workflows are written independently. They contain **no copied third-party text, code, tables, images or scripts**. Where E2 draws on a public source, it takes facts, concepts and general technical methods (which copyright does not protect) and expresses them in its own words, structure and examples.

E2 uses that approach for every source, regardless of licence. It treats every source in the same conservative way:

- **Share-alike sources (for example CC BY-SA 4.0).** No text is reproduced, so no share-alike obligation attaches to E2.
- **Sources with no licence.** No text is reproduced, and nothing from them is redistributed.
- **Permissive sources (MIT, Apache-2.0, BSD, CC BY).** No text is reproduced either, so their notice requirements are not triggered. They are still credited below.

Skill files do not cite sources. Provenance is kept in the evidence layer instead:

- [evidence/source-registry.yaml](evidence/source-registry.yaml): what each source is, its evidence class, and its redistribution status.
- [evidence/skill-source-map.yaml](evidence/skill-source-map.yaml): which sources informed which skill.
- [evidence/third-party-sources.yaml](evidence/third-party-sources.yaml): for each third-party source, its licence, the licence evidence, the material actually inspected, how it was treated, and the skills it informed.
- [evidence/external-audit/](evidence/external-audit/): per-file inspection records for external skill repositories, at the recorded commit. A licence recorded there is an observation, not legal advice; uncertain licences are flagged for human review. Licence files below a repository root are listed per audit, because the root licence may not cover every file.
- [evidence/external-discovery.json](evidence/external-discovery.json): repositories found but not yet inspected. Nothing from them has been used; candidates with unclear, copyleft, share-alike or nested licences are flagged for human review before any inspection.

## Licences of the sources

| Source | Licence observed | How E2 treats it |
|---|---|---|
| OWASP ASVS, OWASP Top 10, OWASP API Security Top 10, OWASP Cheat Sheet Series | CC BY-SA 4.0 | Independent authoring only; no text reproduced |
| OWASP GenAI Security Project, LLM Top 10 repository | No licence file in the repository | Independent authoring only |
| MITRE ATT&CK data | MITRE ATT&CK terms of use (royalty-free; copies must carry MITRE's notice) | Only the names of tactics and techniques are used; no ATT&CK data is copied |
| NIST Secure Software Development Framework | U.S. Government work | Independent authoring |
| Google engineering practices | CC BY 3.0 | Independent authoring |
| Kubernetes documentation | CC BY 4.0 | Independent authoring |
| AWS Well-Architected Framework, Azure Well-Architected Framework, Google SRE workbook | Publisher's terms (all rights reserved or documentation terms) | Facts and general methods only |
| Hugging Face Transformers | Apache-2.0 | Independent authoring |
| scikit-learn | BSD-3-Clause | Independent authoring |
| PyTorch | BSD-style | Independent authoring |
| anthropics/skills | Per-skill licence files (Apache-2.0 in the skills inspected) | Independent authoring; no skill files, scripts or assets imported |
| obra/superpowers, github/awesome-copilot | MIT | Independent authoring; no skill files, scripts or assets imported |
| openai/plugins, openai/skills (deprecated), vercel-labs/agent-skills | No repository licence (some sub-folders carry their own) | Independent authoring only; no files imported |
| cloudflare/skills | Apache-2.0 | Reviewed per file for concepts; nothing imported |
| cloudflare/security-audit-skill, microsoft/skills, microsoft/hve-core, erphq/skills | MIT | Independent authoring; no skill files, scripts or assets imported |
| astDeniss/business-skills | No repository licence | Treated as all rights reserved; concepts only, flagged for human licence review |
| Awesome Claude Skills indexes (murphyagi: MIT; ComposioHQ: no licence) | As stated | Used only to see which capabilities exist; no content used |
| Government and intergovernmental publications (for example NIST, US regulators, ILO, OECD, EU law) | Public-domain government work, or the publisher's reuse terms | Facts and requirements restated in E2's own words; nothing copied |
| Paid standards (ISO, IEC, ISA, ASME and similar) | All rights reserved | Only public overview pages were read; requirements described in general terms, never quoted. The registry caveat says so for each standard |
| Accounting, audit and valuation standards (IFRS, FASB, PCAOB, IVSC, IIA) | Publisher's terms | Concepts only; no paragraphs reproduced |
| Official product documentation (PostgreSQL, Python, Rust, TypeScript, Terraform, OpenTofu, Kafka, Flink, MLflow and others) | Each project's documentation licence | Independent authoring; code examples are E2's own and were run where a toolchain was available |
| Open textbooks and course material (OpenStax, MIT OpenCourseWare, Open Data Structures and others) | Creative Commons licences, as stated by each publisher | Independent authoring; no text, figures or exercises reproduced |
| Free-to-read books that are not openly licensed (for example Forecasting: Principles and Practice) | All rights reserved | Concepts and methods only |
| KCS practices guide | CC BY-NC | Concepts only; no text reproduced |
| Peer-reviewed papers and practitioner books | Publisher's terms | Ideas and published results described in E2's own words |
| xberg-io/tree-sitter-language-pack (commit `6d371e7`) and GitHub Linguist | MIT | Language identifiers, aliases, extensions and grammar provenance are recorded as metadata in `languages/registry.json`; no grammar, parser or pack code is redistributed |
| Individual Tree-sitter grammars listed in `languages/registry.json` | Per grammar, read from each grammar's licence file at the pinned revision (mostly MIT; also Apache-2.0, BSD, ISC and others) | Recorded for provenance only and not redistributed. All 21 previously flagged grammars were re-checked on 2027-01-02 against the licence files at their pinned revisions, and 10 are now resolved. The other 11 (no licence file, conflicting declarations, or special licence conditions) remain in `licence_review_required` for human review before any redistribution. No GPL, LGPL or MPL grammar licence was found |
| Laws, regulations and official guidance summarised in `compliance/` (GDPR, UK GDPR, India DPDP Act and Rules, CERT-In directions, CCPA/CPRA, HIPAA, EU AI Act) | Official texts under each government's reuse terms | Obligations restated in E2's own words with citations; not legal advice |
| PCI DSS, SOC 2 criteria, ISO/IEC 27001 and 27701, WCAG | Publisher's terms (PCI SSC, AICPA, ISO/IEC, W3C) | Described in general terms from public pages; no requirement text reproduced |

E2 imports no third-party scripts, hooks, agent definitions or tool configurations. All automation in E2 is its own Rust code in `src/`.

## Trademarks

OWASP is a registered trademark of the OWASP Foundation. ATT&CK is a registered trademark of The MITRE Corporation. Kubernetes is a registered trademark of The Linux Foundation. AWS, Azure, PyTorch, Hugging Face and the other product names mentioned in E2 are trademarks of their respective owners. Naming them describes what a technique applies to; it does not imply endorsement.

## Reporting a concern

If you believe E2 material reproduces protected third-party expression, open an issue that identifies the file and the source. The material will be reviewed and rewritten or removed.
