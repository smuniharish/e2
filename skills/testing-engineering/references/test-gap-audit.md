# Test gap audit

A repeatable procedure for finding where behaviour that matters is not actually tested, for a module, a service or a whole repository.

## 1. Scope and depth
State the scope (paths, services) and depth before starting. For a whole repository, audit the highest-risk areas in full and the rest by sampling; say which was which in the report.

## 2. Source-to-test mapping
1. List the units of behaviour in scope: public functions and endpoints, message handlers, scheduled jobs, migrations, configuration-driven branches, error paths.
2. For each, find the tests that exercise it: by imports and calls, by route or handler names in integration tests, and by coverage data where available (line or branch coverage shows what ran, not what was checked).
3. For each mapping, note the test level (unit, integration, end-to-end) and whether the test asserts on the behaviour's observable result.

## 3. Detect tests that do not really test
Flag a test as not covering the behaviour when it:
- replaces the unit under test, or the collaborator whose interaction is the behaviour, with a mock or stub, so only the mock's configuration is verified;
- has no assertion, asserts only that no exception was thrown where a result matters, or asserts on a snapshot nobody reviews;
- is skipped, quarantined, conditionally disabled or excluded by configuration in the pipeline that gates release;
- passes when the code under test is deliberately broken (a quick manual mutation or a mutation-testing tool proves this).

## 4. Risk-ranked gap rubric
| Priority | Definition | Example |
|---|---|---|
| P0 | Critical behaviour (money, security, data integrity, safety, legal obligation) with no effective test at any level | authorisation check on a data-export endpoint untested |
| P1 | Important behaviour tested only on the happy path, or only through mocks of itself | payment retry logic with failure branches untested |
| P2 | Moderate-impact behaviour untested, or tested at a slow level when a fast one would do | formatting of statements covered only by one end-to-end test |
| P3 | Low-impact or rarely used behaviour untested | admin-only diagnostic command |

Rank by impact if wrong and likelihood of change or defect (recent churn, defect history, complexity).

## 5. Confirmed versus inferred gaps
- **Confirmed:** you inspected the tests and the code and showed the behaviour is not asserted, or a deliberate break was not caught.
- **Inferred:** from coverage numbers, naming or absence of obvious tests, without inspection. Report inferred gaps separately and do not rank them above P2 until confirmed.

## 6. Report
For each gap: behaviour and location (file and line), priority, confirmed or inferred, evidence (test names inspected, coverage data, mutation result) and a suggested test (level and assertion). Close with counts per priority, the number of units inspected out of the number in scope, and what was sampled or not audited.
