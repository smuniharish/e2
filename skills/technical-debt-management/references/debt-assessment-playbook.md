# Debt assessment playbook

## 1. Detection signals
| Signal | Where to look | What it suggests |
|---|---|---|
| High change frequency x high complexity | git history + static analyser | Interest-bearing hotspot |
| Co-change across module boundaries | git history (files committed together) | Hidden coupling, wrong boundary |
| Defect density per module | issue tracker linked to commits or paths | Fragile design or missing tests |
| Repeated incidents in the same component | postmortems | Structural reliability debt |
| Long review times / large diffs for small features | code review tool | Change amplification |
| Few authors on a critical module | `git shortlog -sn HEAD -- <path>` | Knowledge concentration (bus factor) |
| Flaky or skipped tests | CI history | Test debt eroding trust |
| Manual release or provisioning steps | runbooks, release checklists | Build and infrastructure debt |
| Dependencies past end of support | dependency inventory vs published support dates | Deadline-driven debt |
| Deferred-work markers (FIXME, HACK and similar) with age | `git blame` on markers | Recorded deliberate debt, possibly forgotten |
| Workarounds in many callers | search for repeated adapter or guard code | Missing abstraction or broken contract |

## 2. Commands

Change frequency (last 12 months, excluding merges):
```bash
git log --since="12 months ago" --format= --name-only --no-merges \
  | grep -v '^$' | sort | uniq -c | sort -rn | head -50
```

Authors per path (knowledge concentration):
```bash
git shortlog -sn --no-merges --since="12 months ago" HEAD -- src/pricing/   # HEAD: shortlog reads stdin when not on a terminal
```

Age of deferred-work markers:
```bash
git grep -n -E "TO[D]O|FIXME|HACK" -- 'src/*' | head -100
# then for a given file and line:
git blame -L <line>,<line> -- <file>
```

Co-change pairs (Python, reads git log from stdin):
```python
# usage: git log --since="12 months ago" --format="--%H" --name-only --no-merges | python cochange.py
import sys, itertools, collections

commits, current = [], []
for line in sys.stdin:
    line = line.strip()
    if line.startswith("--"):
        if current:
            commits.append(current)
        current = []
    elif line:
        current.append(line)
if current:
    commits.append(current)

pair_counts = collections.Counter()
file_counts = collections.Counter()
for files in commits:
    if len(files) > 30:  # skip mass reformatting/renames
        continue
    unique = sorted(set(files))
    file_counts.update(unique)
    pair_counts.update(itertools.combinations(unique, 2))

for (a, b), n in pair_counts.most_common(30):
    degree = n / min(file_counts[a], file_counts[b])
    if n >= 5:
        print(f"{n:4d}  {degree:5.0%}  {a}  <->  {b}")
```
Interpretation: high co-change degree between files in different modules or contexts points at a boundary problem. Within one module it is usually normal.

Exclusions before analysing: generated code, lock files, vendored dependencies, migrations folders (analyse separately), formatting-only commits (identify by commit message conventions or `--ignore-revs-file` for blame).

## 3. Scoring sheet
Score each validated candidate 1-5 on each dimension, with evidence notes.

| Dimension | 1 | 3 | 5 |
|---|---|---|---|
| Change interest | rarely touched | touched monthly with some friction | touched weekly, each change slow or risky |
| Defect / incident impact | none recorded | occasional minor defects | repeated customer-visible incidents |
| Roadmap exposure | no planned work | some planned work | major planned initiative depends on it |
| Risk / deadline | none | support ends > 12 months | support ends < 6 months or compliance date |
| Principal (effort) | > 1 quarter of team time | a few weeks | days |

Priority = (Change interest + Defect impact + Roadmap exposure + Risk) x Principal score. Higher is more urgent. Override with explicit rationale for security or legal exposure. Re-score quarterly.

## 4. Strategy selection
| Situation | Strategy | Notes |
|---|---|---|
| Feature about to touch the area | Preparatory refactoring inside the feature | Make the change easy, then make the easy change |
| Large module with many callers | Introduce an interface, migrate callers, replace implementation | Branch by abstraction |
| Legacy subsystem with clear entry points | Strangler: route slice by slice | Requires routing layer and parity checks |
| Duplicate logic in several places | Consolidate behind one owner, then delete copies | Characterisation tests on each copy first |
| Unsupported dependency | Upgrade path or replacement; adapter to isolate | See `dependency-engineering` |
| Missing tests on critical paths | Characterisation tests before any change | Pin current behaviour, including quirks |
| Dormant but ugly | Accept; document | Revisit only if it becomes a hotspot |

## 5. Strangler plan outline
1. Identify the seam where requests enter the legacy component (HTTP route, message topic, function boundary).
2. Put a routing facade in front that can send each capability to old or new implementation, controlled by configuration or flag.
3. Pick the first slice: valuable, low-risk, well-bounded (for example a read-only endpoint).
4. Build the new implementation with tests derived from characterisation of the old behaviour.
5. Run in shadow or comparison mode where possible: call both, serve old, log differences.
6. Cut over the slice gradually (percentage or cohort), monitor errors and parity, keep rollback.
7. Remove the old code path for that slice once stable for an agreed period.
8. Repeat; track remaining slices; stop when the remaining legacy is cheaper to keep than to replace.
Data: decide early whether the new implementation owns its own store (with sync or migration) or shares the legacy store temporarily; shared stores prolong coupling.

## 6. Guardrails that prevent new debt
| Guardrail | Example implementation |
|---|---|
| Dependency direction rules | architecture tests (import-linter, ArchUnit, dependency-cruiser) in CI |
| Complexity ceiling for new or changed functions | analyser threshold applied to changed files only, so legacy does not block |
| No new usage of deprecated APIs | lint rule or banned-API list |
| Tests required with behaviour changes | review checklist; coverage on changed lines as a signal, not a gate alone |
| Deliberate debt recorded | ADR or register entry with repayment trigger, linked from code comment |
| Dependency freshness | automated update PRs plus support-date alerts |
| Definition of done | includes docs, observability and cleanup of temporary flags |

Prove each guardrail works by introducing a violating change in a test branch and observing the failure.

## 7. Stakeholder report template
```markdown
# Engineering health report - <period>

## Summary
Top 3 debt items are adding an estimated <range> engineer-days per quarter and contributed to <n> incidents.
We propose <allocation> of capacity next quarter, focused on <items>, expected to <outcome>.

## Items
| Item | Business effect | Evidence | Plan | Expected result | Owner |
|---|---|---|---|---|---|
| Pricing duplication | regional pricing launch slower, billing errors | 3 incidents, 78% co-change | consolidate before regional launch | launch work estimate drops by ~30%; zero divergence incidents | Payments |

## Deadlines
- Runtime X end of support <date>: upgrade scheduled <sprint>.

## Results from last period
- <item>: <measured before> -> <measured after>.

## Risks accepted
- <item>: accepted because <reason>; revisit <date>.
```
Use the audience's terms: delivery time, incidents, customer impact, compliance dates, cost. Avoid jargon such as "cyclomatic complexity" in the summary; keep it in the appendix.

## 8. Anti-patterns in debt programmes
- Measuring success by number of register items closed rather than outcome metrics.
- Letting the register grow without pruning; items older than a year with no movement should be re-validated or accepted.
- Assigning all debt work to a separate "cleanup team" disconnected from feature owners.
- Rewarding heroic firefighting over prevention.
