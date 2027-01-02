# Documentation integrity

Procedures that keep documentation true to the system it describes, consistent across languages and lawful to publish: drift audits, localisation parity, reuse of external text, and machine-readable indexes. For choosing documentation types (tutorial, how-to, reference, explanation), their templates and Markdown conventions, use the documentation craft reference in `humanized-writing`.

## 1. Code-versus-docs drift audit

1. **Inventory documentation surfaces** in scope: READMEs, docs sites, API references, runbooks, help articles, code comments that state behaviour, command help text, configuration samples, release notes. Record each surface, its owner and whether it is hand-written or generated.
2. **Extract checkable statements:** commands, flags, defaults, configuration keys, endpoints and fields, limits, version numbers, supported platforms, file paths.
3. **Compare each with the source of truth** (code, schema, configuration, test, or a command run). Record both sides for every mismatch: the doc location and text, and the code location or command output.
4. **Rate severity.**

| Severity | Meaning | Example |
|---|---|---|
| Critical | Following the doc causes data loss, security exposure or a failed operation with harm | Restore procedure names a flag that now deletes data |
| High | Following the doc fails or gives a wrong result | Removed endpoint still documented |
| Medium | Incomplete or misleading, but the reader can recover | New required field missing from the example |
| Low | Cosmetic or stale wording | Old product name |

5. **Handle generated docs at the generator.** For API references or help text produced from code or schema, fix the source annotations or generator and regenerate; hand edits to generated output are lost.
6. **Back counts and negative claims with the search scope.** "No other references found" is valid only with the paths, patterns, tools and revision searched. State what was not searched (binary assets, other repositories, external wikis).
7. **Report** the mismatch list with severity, owner and fix, and add a check that would have caught each class of drift (doc tests, example execution, link checks, schema diff).

**Should:** run drift checks in CI for executable examples and links, and schedule a manual audit for prose procedures.

### Local versus CI results

Report results from a developer machine and from CI separately, with the command, tool version and configuration file used for each. A local pass does not prove a CI pass: configuration, tool versions, spell-check dictionaries and file sets differ. Resolve which configuration is authoritative (the file CI reads) before fixing findings. Do not paste document content that is confidential into external checking services.

## 2. Localisation parity

Localisation adapts content to a locale: language, number, date and currency formats, examples, legal requirements and cultural references. It is more than translation.

1. **Terminology glossary** per language: source term, approved translation, do-not-translate terms (product names, commands, code), definitions and owner.
2. **Structural parity:** every locale has the same pages, headings, anchors, code blocks, tables and images as the source version, unless an intentional local difference is recorded.
3. **Link parity:** internal links point to the same-locale page where it exists and fall back explicitly; anchors resolve; external links are checked.
4. **Completeness per locale:** track, per page, the source version translated, date and status (current, outdated, missing). Show readers when a translation is older than the source.
5. **Qualified human review:** a reviewer fluent in the target language and familiar with the subject reviews before publication; machine translation may be used for drafts but is not published unreviewed for safety, legal, financial or medical content.
6. **Locale configuration:** language tags, default locale, fallback rules and search indexing per locale are set in the publishing tool and tested.

**Should:** block publication of a locale page whose structure or links fail parity checks, and show a visible notice when the page is behind the source.

## 3. Reusing external text and standards

Source classes and default treatment:

| Source class | Examples | Default |
|---|---|---|
| Own organisation | Internal docs you own | Reuse freely within licence and confidentiality rules |
| Permissive licence | MIT, BSD, Apache-2.0, CC BY | Reuse allowed with the required attribution and licence notice |
| Share-alike licence | CC BY-SA | Adapted material must carry the same or a compatible licence; do not mix into content under an incompatible licence |
| Public-domain or government works | Many national government publications | Check the jurisdiction's rules; attribute anyway for traceability |
| All rights reserved | Most vendor docs, books, articles, paid standards (ISO, IEC, many national standards) | Paraphrase and cite; quote only short passages where the law allows; never reproduce standard text, tables or figures |

Rules:

1. **Paraphrase first.** Write original text that explains the idea in your own words and cite the source; copying is the exception, with a recorded reason.
2. **Attribution block** for reused material: title, author or owner, source link, licence, and whether it was modified.
3. **Third-party notices:** keep a notices file listing every reused third-party text or asset with its licence.
4. **Declare combined licences with SPDX expressions** (for example `MIT AND CC-BY-4.0`) where content carries more than one licence; use `LicenseRef-` identifiers for licences not on the SPDX list.
5. **Restricted standards:** reference clause numbers and summarise requirements; link to the official purchase or reading-room page.

**Should:** route licence compatibility questions for code to `dependency-engineering` and legal questions to the legal owner.

## 4. Machine-readable documentation indexes (llms.txt)

llms.txt is a community proposal, not a standard: a Markdown file (at `/llms.txt` or under a docs path) with a title, a short summary, optional notes and sections of links to clean Markdown versions of key pages. Some sites also offer a fuller concatenated file.

**Consider:** publishing one when agents are a material audience for your docs. If you do:

1. Keep the index short enough to fit in a model's context; put detail behind links.
2. Link only to pages that exist and are public; validate links in CI.
3. Set and check a maximum size for the index and any full-content file.
4. Exclude confidential or access-controlled content; an index is public.
5. Regenerate it when the docs change, from the same source as the human docs.
