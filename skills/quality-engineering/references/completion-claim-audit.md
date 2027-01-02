# Completion-claim audit

How to check a claim that work is done ("all tests pass", "migration complete", "feature shipped") against evidence, and how to catch false greens - signals that report success without having checked anything.

## 1. Break the claim into outcomes
List each outcome the claim implies (for example: feature works for both account types, data migrated for all tenants, docs updated, pipeline green). Audit each outcome separately; one strong piece of evidence for one outcome does not carry to the others.

## 2. Look for false greens
| Pattern | How to detect |
|---|---|
| CI step that cannot fail | command's exit status ignored (a trailing "or true" fallback, `continue-on-error`, missing `pipefail`), step marked optional, or script always exits 0; break the input and see whether the step fails |
| Suite skipped or empty | test report shows zero or far fewer tests than usual; skip or focus markers committed; path filters that exclude the changed code |
| Tests mock the unit under test | assertions verify the mock, not the behaviour (see the test gap audit in `testing-engineering`) |
| Silent fallback | code returns demo, cached or default data when the real source fails, so a dependency failure still looks like success; check logs for fallback paths and test with the dependency down |
| Stale or wrong artefact | evidence from a different commit, branch, environment or earlier run; compare commit ids and timestamps |
| Partial scope reported as whole | "migrated" counts only the first batch; "passes" refers to one platform |

## 3. Grade evidence per outcome
| Grade | Evidence |
|---|---|
| Verified | independent, reproducible evidence tied to the exact version: test results for the commit with meaningful assertions, reconciliation counts, observed production metric |
| Supported | evidence exists but is indirect or partial: manual check by the author, sample only, screenshot |
| Asserted | statement without evidence |
| Contradicted | evidence shows the outcome is not met |

## 4. Report with counts and denominators
State each outcome with its grade and evidence link. Summarise as counts with denominators (for example "7 of 9 outcomes verified, 1 supported, 1 asserted; 412 of 415 tests ran, 3 skipped with issue links"). Never report a percentage without the underlying counts, and list every false-green pattern found with its fix owner.
