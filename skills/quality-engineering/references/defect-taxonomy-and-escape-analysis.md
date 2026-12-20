# Defect Taxonomy and Escape Analysis

Defect data is one of the cheapest sources of process insight an engineering organisation has - if it is captured consistently and analysed for patterns rather than blame.

## 1. Orthogonal defect attributes

Capture a few attributes whose values are mutually exclusive and independent of each other. "Orthogonal" means each attribute answers a different question, so their distributions can be read as separate signals.

### Defect type (what the fix changed)
Recorded by the person who fixes the defect, based on the nature of the correction:

| Type | The fix... | Process signal when over-represented |
|---|---|---|
| Function | Changed capability, feature or design affecting users or interfaces significantly | Requirements or high-level design gaps |
| Interface | Corrected interaction between components, modules, APIs, parameter lists | Weak interface specs; missing contract tests |
| Checking | Added or corrected validation of data, values or conditions | Missing input validation, boundary tests |
| Assignment | Corrected initialisation or a value assignment | Coding-level slips; unit tests and static analysis |
| Timing / serialisation | Corrected shared-resource handling, ordering, concurrency | Concurrency design; stress and race testing |
| Build / package / merge | Fixed build scripts, packaging, version control merges, dependency versions | Build and release process |
| Documentation | Corrected publications, help, maintenance notes | Documentation review |
| Algorithm | Corrected efficiency or correctness of an algorithm or data structure without changing design | Design review; property-based testing |

Also record whether the fix was for **missing** code or **incorrect** code: missing logic points to requirements and design; incorrect logic to implementation.

### Trigger (what condition exposed it)
Recorded by the person who found it. Triggers differ by activity:
- **Review and inspection triggers:** design conformance, logic or flow, backward compatibility, lateral compatibility, concurrency, internal document, language dependency, side effects, rare situation.
- **Unit and function test triggers:** simple path, complex path, test coverage, test variation, test sequencing, test interaction.
- **System test and field triggers:** workload or stress, recovery or exception, start-up or restart, hardware configuration, software configuration, normal mode.

If field defects are dominated by triggers such as recovery, configuration or workload, the test strategy is not exercising those conditions; add them deliberately.

### Phases
- **Origin phase:** where the defect was introduced (requirements, architecture, design, code, build, configuration, deployment, operations).
- **Detection phase:** where it was found (review, unit, integration, system, acceptance, production by monitoring, production by customer).

### Other fields
Severity (user and business impact, defined with examples), component, release found and fixed, root-cause note, link to the fixing change.

### Data quality
- Keep the lists short and defined with examples; provide a "cannot tell" value rather than forcing a guess.
- Sample 20-30 defects per quarter and have two people classify them independently; if agreement is poor, improve definitions before analysing.
- Do not tie these attributes to individual evaluation; the data will be gamed.

## 2. Reading distributions

- Compare the type distribution across phases or releases, not against a universal norm. Early in a project, function and interface defects dominate; as it stabilises, assignment and checking defects should dominate. Function defects still arriving late suggests the design is not stable.
- Plot triggers against the activity that found them. Field triggers appearing in large numbers mean system testing is not representative.
- Plot defect arrival over time per release; a curve that does not flatten before release means the product is not converging.
- Combine with origin phase to find the activities that inject the most defects.

## 3. Phase containment and escapes

Build an origin x detection matrix. Executed example (Python 3.14; counts are illustrative):

```python
phases = ["requirements", "design", "code", "test", "production"]
# found[origin][detected] = count; detection can only happen at or after origin
found = {
    "requirements": {"requirements": 12, "design": 6, "code": 2, "test": 9, "production": 5},
    "design":       {"design": 20, "code": 8, "test": 11, "production": 4},
    "code":         {"code": 140, "test": 60, "production": 18},
}
for origin, row in found.items():
    total = sum(row.values())
    contained = row.get(origin, 0)
    escaped_to_customer = row.get("production", 0)
    print(f"{origin:12} total={total:3} containment={contained / total:.0%} "
          f"customer_escape={escaped_to_customer / total:.0%}")

all_defects = sum(sum(r.values()) for r in found.values())
pre_release = sum(v for r in found.values() for k, v in r.items() if k != "production")
print(f"defect removal efficiency before release = {pre_release / all_defects:.1%}")
```
Observed output:
```text
requirements total= 34 containment=35% customer_escape=15%
design       total= 43 containment=47% customer_escape=9%
code         total=218 containment=64% customer_escape=8%
defect removal efficiency before release = 90.8%
```

Interpretation:
- Requirements defects are poorly contained (35%) and escape to customers at nearly twice the rate of code defects. Better requirement reviews and example-based acceptance criteria would pay off more than more unit tests.
- Defect removal efficiency (share found before release) is only meaningful with a fixed observation window for production defects (for example 90 days after release); otherwise it looks better simply because customers have not yet found the rest.
- Small counts make percentages unstable; show the counts and use intervals or trends across several releases.

## 4. Escape analysis procedure

For each escaped defect (customer-found, or found later than its reasonable detection phase), within a fixed time after the fix:

1. **Describe** the defect and its impact in plain language.
2. **Classify** with the taxonomy (type, trigger, origin, detection).
3. **Identify the missed opportunity:** which earlier activity should have found it - requirement review, design review, unit test, contract test, system test, performance test, monitoring?
4. **Ask why it was missed,** choosing from systemic causes: no test of that kind existed; test existed but the oracle was wrong; test environment differed from production (data, configuration, scale); requirement was ambiguous or missing; reviewer lacked context; change was rushed through an exception path; monitoring did not cover the symptom.
5. **Decide the class-level action:** a guard that prevents or detects the whole class, not just this instance (a validation library, a lint rule, a contract test pattern, a production-like test data set, a checklist item for reviews).
6. **Assign an owner and date,** and define how effectiveness will be measured (fewer escapes of that type or trigger over the next releases).
7. **Review in aggregate** each quarter: which classes recur, which actions worked.

Use the `root-cause-analysis` skill for complex or high-severity cases.

## 5. Cost of quality

| Category | Examples | Direction |
|---|---|---|
| Prevention | Training, requirement and design reviews, coding standards, static analysis tooling, threat and hazard analysis | Invest |
| Appraisal | Testing, inspections, audits, test environments | Optimise |
| Internal failure | Rework of defects found before release, re-testing, delayed releases | Reduce |
| External failure | Incidents, support, refunds, penalties, hotfixes, reputational damage | Reduce most |

Estimating even roughly (hours per defect fixed by phase, incident costs) helps argue for prevention. The cost of a defect generally rises the later it is found, but the multiplier varies widely by context; measure your own rather than quoting folklore ratios.
