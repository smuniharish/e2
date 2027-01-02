# Documentation craft

Practical rules for writing and reviewing technical and business documents: how to co-author in stages, how to keep artefacts free of request narration and real identifiers, how to choose a document type, and Markdown conventions a linter can check.

## 1. Staged co-authoring and cold-reader testing

1. **Gather context.** Purpose, reader, decision or task the document serves, constraints, sources and the owner who approves it. Write these at the top of the working draft and agree them before drafting.
2. **Agree the outline.** Section headings with one line each on what the section must achieve. Change the outline, not the prose, when the structure is wrong.
3. **Draft and iterate section by section.** Finish one section, get the owner's comments, then move on. Keep a short list of open questions instead of guessing.
4. **Cold-reader test.** Give the draft to a reader from the intended audience who has not seen the context or earlier drafts. Ask them to state, in their own words, the main point and what they would do next; then ask where they stopped, re-read or guessed. A paraphrase that differs from the intended meaning is a defect in the text, not in the reader.
5. **Record gaps and fix.** Log each gap found (missing definition, assumed knowledge, ambiguous step), the change made, and re-test if the gaps were material. Plan to test at least twice for documents with many readers.

**Should:** use a reader with no prior context for the test; an author or reviewer who helped draft it cannot see the gaps.

## 2. Artefacts read as if they always belonged

Code comments, documentation, commit bodies and generated files must describe the thing itself, not the conversation or request that produced it.

| Before (narrates the request or change) | After |
|---|---|
| `// Added this check as you asked, to fix the bug` | `// Reject negative quantities; the ledger cannot represent them.` |
| "As requested, this section now explains retries." | "Retries use exponential back-off up to five attempts." |
| "Updated the function to be faster than before." | "Uses a hash lookup, so lookups are constant time on average." |
| `# TODO from user: rename later` | (Raise an issue; keep the code clean.) |

Review check: search the change for phrases such as "as requested", "as you asked", "per your instructions", "the user", "now", "updated to", "new version", "changed from", and for pasted prompt or instruction text. Each hit is rewritten to state the fact or removed. Change history belongs in version control and changelogs.

**Should:** keep comments for the reason behind non-obvious code, not for what the code visibly does.

## 3. Placeholders and reserved example identifiers

Examples must not expose real customers, colleagues, hosts, paths or addresses from the working context.

| Kind | Use | Avoid |
|---|---|---|
| Domain names | `example.com`, `example.org`, `example.net`; `.example` for documentation; `.test` for test code; `.invalid` for names that must not resolve | Real company or client domains |
| IPv4 addresses | 192.0.2.0/24, 198.51.100.0/24, 203.0.113.0/24 | Production or public addresses |
| IPv6 addresses | 2001:db8::/32 | Real prefixes |
| People and organisations | Generic role names ("the account owner", "Supplier A") or clearly fictional names | Names or emails of real people from the context |
| Paths and hosts | `/srv/app`, `db.internal.example` | Real internal hostnames, share paths, tenant IDs |
| Secrets | Obvious dummies such as `REPLACE_ME` | Anything that looks like a working key |

Match placeholders to the platform (Windows paths for Windows examples) so the example still runs once values are substituted.

Review check: scan examples and docs for e-mail addresses, domains not in the reserved list, IP addresses outside the documentation ranges, customer or project code names, and key-like strings. Replace or justify each.

## 4. Choose the documentation type

Readers come with one of four needs. Mixing them in one page serves none well.

| Type | Reader need | Orientation | Structure template | Keep out |
|---|---|---|---|---|
| Tutorial | Learn by doing, as a beginner | Learning | Goal; prerequisites; numbered steps that always work; visible result after each step; what was learned; next step | Options, alternatives, long explanation |
| How-to guide | Complete a specific task, already competent | Goal | Title "How to ..."; when to use; prerequisites; steps; variations; troubleshooting | Teaching basics, background theory |
| Reference | Look up accurate facts | Information | Consistent entries mirroring the product structure: name, syntax, parameters, defaults, return or result, errors, example | Instructions, opinions |
| Explanation | Understand why and how it fits together | Understanding | Context; concepts; design choices and trade-offs; alternatives; links | Step-by-step instructions |

Selection rules: decide the reader and whether they are studying or working, and whether they need action or knowledge. If a page needs two types, split it and link the pages. Knowledge-base content types and lifecycle are covered in `knowledge-management`.

## 5. Markdown conventions (linter-checkable)

| Convention | Why | Typical markdownlint rule |
|---|---|---|
| One top-level heading; heading levels increase by one | Structure and screen-reader navigation | MD001, MD025 |
| ATX headings (`#`) used consistently | Predictable rendering | MD003 |
| Consistent unordered list marker and indentation | Readable diffs | MD004, MD007 |
| Fenced code blocks with a language tag | Highlighting and copy safety | MD040, MD046 |
| Alt text on every image describing its purpose | Accessibility | MD045 |
| No bare URLs; descriptive link text | Accessible, renders as links | MD034, MD059 |
| Blank lines around headings, lists and fences | Portable rendering across CommonMark parsers | MD022, MD031, MD032 |
| Tables with a header row and consistent pipes | Renders in GitHub Flavoured Markdown | MD055, MD056 |
| Front matter only where the publishing tool reads it, with the fields that tool requires | Avoid stray metadata | (tool-specific) |

**Should:** run a Markdown linter with a committed configuration in CI and locally, and record any disabled rule with a reason.

**Consider:** rule numbers change between linter versions; confirm them against the installed version before citing them in configuration.

## 6. Documentation drift

Drift audits (code versus docs) and local versus CI check reporting are covered in the `knowledge-management` reference "Documentation integrity".
