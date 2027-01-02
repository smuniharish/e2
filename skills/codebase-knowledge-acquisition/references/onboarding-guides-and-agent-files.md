# Onboarding guides and agent instruction files

How to turn a codebase map into audience-specific onboarding guides and into an agent instruction file (`AGENTS.md`), with every statement traceable to repository evidence.

## 1. Evidence rule

Every statement in a guide cites its evidence: a file path with line range, a command and its observed output, a commit, or an existing document. Statements without evidence are moved to an "Unverified" list or removed. Prefer linking to the source over copying it, so the guide does not drift.

Example: "Requests enter through the HTTP router (`src/server/router.ts` lines 12-48) and are authorised in middleware (`src/server/auth.ts` lines 5-31)." Not: "The app uses a standard layered architecture."

## 2. Audience-segmented guide outlines

Write one guide per audience rather than one guide for everyone. Keep each short and link to the shared codebase map for detail.

| Audience | Goal | Outline |
|---|---|---|
| New contributor | Make a first safe change within days | Purpose in two sentences; set-up commands verified on a clean checkout; repository layout; one traced request or job end to end; how to run tests and linters; conventions with examples; a suggested first task; where to ask |
| Senior or staff engineer | Judge design health and risk | Architecture and boundaries with evidence; data ownership and flows; dependencies and their versions; hot spots from change history; known debt and decisions (link ADRs); operational characteristics; open questions |
| Engineering manager or executive | Understand capability, risk and cost | What the system does for users; major components in plain words; delivery health signals (build, test, release frequency if measurable); key risks with business impact; knowledge concentration; decisions needed |
| Product manager | Know what is possible and where change is costly | User-facing capabilities mapped to components; configuration and feature flags; data captured; integration points; constraints that affect the roadmap; who owns what |

**Should:** state for each guide the commit or date it describes, and re-verify commands when the guide is revised.

**Should:** mark inferred statements as inferences, and list areas not inspected.

## 3. Authoring an AGENTS.md file

`AGENTS.md` is an open, plain-Markdown convention for giving coding agents the project context a README usually omits. It has no required fields.

Procedure:

1. **Check first.** Search the repository for existing agent instruction files (`AGENTS.md` at any depth and any tool-specific equivalents). If one exists, never overwrite it; propose additions as a reviewed change, or stop and report.
2. **Gather evidence.** Build, test, lint and format commands from build files and CI configuration, verified by running the safe ones; code style from linter and formatter configuration; testing conventions from existing tests; security and data-handling constraints from existing policy files.
3. **Write only the sections that have evidence.** Typical sections: project overview, set-up and build commands, test commands, code style and conventions, boundaries (what agents must not touch or run), security considerations, commit and pull-request expectations. Omit sections with nothing verified rather than padding them.
4. **Use precedence deliberately.** In a monorepo, nested `AGENTS.md` files may be placed in sub-projects; tools that follow the convention apply the nearest file to the file being edited, and explicit user instructions in the session override the file. Put shared rules at the root and only local differences in nested files.
5. **Keep it current.** Treat the file as living documentation: update it in the same change that alters commands or conventions.

**Should:** keep secrets, internal hostnames and personal data out of the file; it is usually committed and read by tools.

**Should:** route guidance about agent runtime permissions and approvals to `agent-engineering`; the file guides behaviour but does not enforce it.

## 4. Component pages

For per-component documentation, use the component template in the `architecture-engineering` skill (reference "Enterprise integration and component docs", section 5) and ground its examples in source as in section 1 above.
