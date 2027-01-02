# Technology selection: evidence-backed, contextual choice

Freshness: method-level guidance; tool and registry facts must be re-verified at decision time. Last reviewed 2027-01.

## 1. "Best" means best for these requirements

A technology is recommended because it meets the project's requirements and constraints better than the realistic alternatives. **Popularity, stars, novelty, feature count and frequent AI recommendation are not evidence of fitness.**

Evaluate the options against the dimensions that matter for the decision, and drop the ones that do not:

- functional fit;
- security posture;
- compatibility with runtimes and frameworks;
- reliability;
- maintenance and release stability;
- performance on the project's workload;
- licence;
- operational complexity;
- cost;
- developer experience;
- ecosystem support;
- exit and migration cost.

## 2. Decision sequence

```mermaid
flowchart TD
    Q[Requirement and constraints] --> E{Does the platform or an<br/>existing dependency provide it?}
    E -- yes --> Reuse
    E -- no --> C[List realistic candidates from official sources]
    C --> F[Filter: hard requirements and adoption gates]
    F --> T{Is the evidence enough to decide?}
    T -- no --> P[Time-boxed trial on the real codebase<br/>or report insufficient evidence]
    T -- yes --> D[Compare the survivors on the weighted dimensions]
    P --> D
    D --> R[Decision record: choice, rejected alternatives,<br/>conditions, monitoring]
```

1. **Existing capability first.** Search the platform, the standard library and the current dependency graph. Rule [ENG-MSI-003](../../../principles/engineering-rules.json) makes reuse the default and requires a recorded reason for custom code.
2. **Candidates from primary sources.** Find candidates in official registries and vendor documentation. A search result or blog post can point you to a candidate, but it cannot verify one. Do not invent alternatives to fill a table. If only one realistic option exists, say so.
3. **Hard filters.** Remove candidates that fail a mandatory requirement or a critical adoption gate ([intelligence/adoption-gates.json](../../../intelligence/adoption-gates.json)).
4. **Compare on evidence.** Use the weighted matrix in [decision tools](decision-tools.md). Cite evidence for every score, and mark a score `unknown` when the evidence is missing.
5. **Trial when the evidence is thin.** When published evidence cannot separate the options, measure them on the project itself, within a fixed time box and against agreed acceptance criteria.
6. **Record.** Write a decision record ([intelligence/decisions/](../../../intelligence/decisions/)) with the rejected alternatives, the conditions and the monitoring triggers.

## 3. Example method: choosing a Python type checker

This example is about the method. It deliberately makes no claims about any tool: current versions, capabilities and defects change and must be checked at decision time.

| Question | Evidence to collect |
|---|---|
| Does it support the project's Python versions and typing features? | Official documentation and release notes |
| Does it understand the frameworks in use (for example, plugins or stubs for Django or SQLAlchemy)? | Documentation, plugin availability, trial run |
| How strict can it be, and how do strictness levels map to the project's goals? | Configuration reference |
| How good are its diagnostics on this codebase (true findings, false positives, clarity)? | Run both checkers on the same commit and triage a sample of the findings |
| Is it fast enough for the editor and CI loop? | Timed runs on the project |
| Does it integrate with the project's editors and CI? | Documentation, trial |
| Is it maintained, with a supported release line? | Release history, issue activity, security policy |
| What does migration cost? | Number of new findings, configuration changes, suppressions needed |

Keep the current tool when the trial shows no benefit that outweighs the migration cost. Apply the same method to formatters, linters, frameworks, databases and services in any language.

## 4. Reporting

State the recommendation, why it fits, why each alternative was rejected, the conditions, the confidence level and what evidence is missing. **When evidence is insufficient, say that instead of recommending anything.**
