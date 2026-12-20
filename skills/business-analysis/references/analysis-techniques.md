# Analysis techniques

Practical templates for the elicitation, modelling and rule-capture steps of the business-analysis workflow.

## 1. Stakeholder analysis grid
| Stakeholder group | Role in change (approver, contributor, user, affected, regulator) | Interest (H/M/L) | Influence (H/M/L) | Current attitude | Key concerns | Engagement approach | Owner |
|---|---|---|---|---|---|---|---|
| Finance approvers | Approver, user | H | H | Cautious | Control over spend limits | Co-design rule workshop; sign-off | Analyst |
| Front-line staff | User | H | L | Mixed | Extra data entry | Observation, prototype testing | Analyst |
| Internal audit | Consulted | M | H | Neutral | Evidence trail | Review of controls in future state | Sponsor |

Engagement by quadrant: high influence and high interest -> collaborate closely and involve in decisions; high influence, low interest -> keep satisfied with concise updates and decision points; low influence, high interest -> keep informed and use as a source of detail; low both -> monitor. Revisit after major decisions because attitudes move.

## 2. Elicitation plan
| Topic | Source | Technique | Preparation | Output | Confirmation |
|---|---|---|---|---|---|
| How claims are actually triaged | Triage staff | Observation of 20 cases, then interview | Observation sheet, consent from manager | Notes with timings and exceptions | Read-back with observed staff |
| Approval thresholds | Policy owner, policy documents | Document analysis, interview | Extract current policy clauses | Draft rule list | Policy owner sign-off |
| Conflicting priorities across regions | Regional managers | Facilitated workshop | Agenda, pre-read of options, decision criteria | Agreed priorities or escalation list | Workshop summary circulated within 2 days |
| Volumes and exception rates | Case system | Data analysis | Data request with definitions | Volume and exception profile | Data owner review |

Good practice: open questions first, then specific; ask for recent real examples ("walk me through the last case you handled"); ask about exceptions and workarounds; separate facts from opinions in notes; never treat a single source as confirmation of a rule.

## 3. Gap analysis template
| Dimension | Current state | Future state | Gap | Option to close | Requirement IDs |
|---|---|---|---|---|---|
| Process | Manual re-keying between two systems | Single entry with automatic transfer | Integration and data mapping | Interface or replacement | SR-12, SR-13, TR-02 |
| People | Approvals by any manager | Approvals by trained delegates per limit | Training and delegation matrix | Training, policy update | BR-04, TR-05 |
| Data | Customer identifiers duplicated | One identifier with match rules | Data cleansing and rule | Migration clean-up | TR-03, SR-20 |
| Rules | Thresholds in staff memory | Documented decision table | Rule capture and owner | Decision table | BR-07 |
| Technology | Spreadsheet tracking | Case management with audit trail | System capability | Configure existing platform | SR-01..SR-11 |

Include at least one option that is not a technology change (policy, training, organization) and compare.

## 4. Decision tables
Construction procedure:
1. List the conditions (inputs) and their possible values; keep each condition independent and atomic.
2. List the actions or outcomes.
3. The number of combinations is the product of the number of values for each condition (2^n for n yes/no conditions).
4. Write rules, using "-" (any value) to collapse combinations that lead to the same action.
5. Check completeness (every combination has a rule) and exclusivity (no combination matches two rules with different actions), or deliberately define a hit policy such as "first match" and document it.
6. Validate the table with the rule owner using real historical cases, including boundary values (exactly at a limit).

Executable completeness and overlap check (Python 3 standard library). It reports zero problems for the table in the skill; delete rule R1 and it reports two gaps.

```python
from itertools import product

conditions = ["existing_customer", "order_over_limit", "credit_check_passed"]
rules = [
    ({"existing_customer": True, "order_over_limit": False, "credit_check_passed": None}, "auto-approve"),
    ({"existing_customer": True, "order_over_limit": True, "credit_check_passed": True}, "approve with manager sign-off"),
    ({"existing_customer": True, "order_over_limit": True, "credit_check_passed": False}, "refer to credit team"),
    ({"existing_customer": False, "order_over_limit": None, "credit_check_passed": True}, "approve with manager sign-off"),
    ({"existing_customer": False, "order_over_limit": None, "credit_check_passed": False}, "decline"),
]

def matches(rule, case):
    return all(v is None or case[k] == v for k, v in rule.items())

problems = 0
for values in product([True, False], repeat=len(conditions)):
    case = dict(zip(conditions, values))
    hits = [action for rule, action in rules if matches(rule, case)]
    if len(hits) != 1:
        problems += 1
        print("GAP or OVERLAP:", case, hits)
print("combinations", 2 ** len(conditions), "problems", problems)
```

For conditions with more than two values (for example amount bands), replace `[True, False]` with the list of values per condition and use `product(*value_lists)`. Where a decision engine or a decision-modelling notation is used, keep this table as the business-owned specification and test the implementation against every combination.

## 5. User stories and acceptance criteria
Story pattern: As a <role>, I want <capability> so that <benefit>. A story is ready when it is independent enough to deliver alone, negotiable in detail, valuable to a named user, estimable, small enough for one iteration and testable.

Acceptance criteria pattern (one scenario per behavior, including negative and boundary cases):

```
Scenario: order exactly at the approval limit
  Given an existing customer with a passed credit check
  And an order value equal to the approval limit
  When the order is submitted
  Then the order is auto-approved
  And the approval reason "within limit" is recorded
```

Boundary decision: state explicitly whether "over limit" means greater than, or greater than or equal to, the limit; ambiguity at boundaries is the most common rule defect.

Splitting large stories: by workflow step, by business rule variant, by data variation, by happy path versus exceptions, by interface (web, batch), never by technical layer alone.

## 6. Context diagram checklist
- The solution in the centre; every external party (people, organizations, systems) around it.
- Every flow labelled with the information or material exchanged and its direction.
- Each flow becomes at least one interface requirement or confirms none is needed.
- Unlabelled or bidirectional "data" arrows are a sign that analysis is incomplete.
