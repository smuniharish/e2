# Onboarding plans and go-live readiness

Templates, checklists and calculations for implementation work. Thresholds shown are examples; set them per product and segment from your own history.

## 1. Sales handoff record
```text
Customer / contract id:            Signed date:          Segment:
Products, quantities, term:        Renewal date:
Business objectives (customer words) and how they will be measured:
First value event proposed:
Stakeholders: name | role | decision rights | attitude | contact
Promises made during sale (verbatim where possible): item | in contract? | owner | status
Technical environment: identity provider, integrations, data sources, constraints
Known risks: description | likelihood | impact | mitigation
Security / privacy requirements and questionnaires answered:
Open questions for kickoff:
```
Handoff is complete only when the onboarding lead has reviewed it with the seller and every promise has a disposition: in scope, change request, or declined with the account owner informed.

## 2. RACI for a project-segment onboarding
| Activity | Provider lead | Provider consultant | Customer project lead | Customer IT | Customer sponsor | Account owner |
|---|---|---|---|---|---|---|
| Onboarding plan | A | C | R | C | I | I |
| Environment and access | C | C | A | R | I | - |
| Configuration | A | R | C | C | - | - |
| Data extraction and cleansing | C | C | A | R | - | - |
| Migration load and reconciliation | A | R | R | C | I | - |
| User enablement | A | R | C | - | I | - |
| Go-live decision | R | C | R | C | A | I |
| Scope change | C | - | R | - | A | R |

R responsible, A accountable (one per row), C consulted, I informed. Check each row has exactly one A.

## 3. Data migration procedure
1. **Inventory**: list objects (for example customers, contacts, open invoices), source systems, volumes, owners and retention rules; exclude data the customer does not need (minimisation).
2. **Profile**: completeness of mandatory fields, duplicates, invalid formats, orphan references, character encoding, date formats.
3. **Map**: source field, transformation rule, target field, default for missing values, owner of the rule; the customer approves the mapping.
4. **Trial load** into a non-production environment with a full extract.
5. **Reconcile**:
   - record counts per object: extracted, rejected (with reasons), loaded; extracted = rejected + loaded;
   - control totals on amounts (for example sum of open balances) and hash totals on identifiers;
   - random sample of records compared field by field by a customer user;
   - referential checks (every contact has a customer).
6. **Disposition defects**: fix in source, fix in rules, or accept with sign-off.
7. **Rehearse cutover** with timings; agree a freeze window on the source system.
8. **Production load** with a backup or rollback point; repeat reconciliation; customer signs.
9. **Decommission or archive** source data according to the customer's retention rules; record where it went.

Example reconciliation: 40,250 customer records extracted, 212 rejected (184 missing mandatory tax identifier, 28 duplicates), 40,038 loaded: 40,038 + 212 = 40,250, reconciled. Open-balance control total 3,482,915.40 at source and in target: matched. A 100-record sample found 2 address-format defects, fixed in the transformation rule and re-loaded.

Sample size note: a sample of 100 with zero defects gives roughly 95 percent confidence that the defect rate is below 3 percent (the "rule of three": 3/n). For higher assurance use larger samples or full automated comparison.

## 4. Go-live readiness checklist
| Area | Criterion | Evidence | Status |
|---|---|---|---|
| Scope | All in-scope workflows tested and accepted | Test log signed by customer | |
| Defects | No open critical or high defects; medium defects have workarounds | Defect list | |
| Data | Final reconciliation signed | Reconciliation record | |
| Integrations | End-to-end tests passed including failure and retry | Test results | |
| Access | Roles assigned; administrators named; leavers removed; least privilege checked | Access review | |
| Security and privacy | Required assessments complete; data residency confirmed | Assessment record | |
| People | Administrators and key users passed practical tasks | Competence records | |
| Support | Customer knows how to raise issues; support has configuration notes; escalation path agreed | Support handoff note | |
| Cutover | Plan with timings, owners, go/no-go point and rollback steps | Cutover plan | |
| Communications | End users informed of date, changes and help channels | Message sent | |
| Hypercare | Team, hours and exit criteria agreed | Hypercare plan | |
| Approval | Customer sponsor and provider lead approve | Signed decision | |

Decision rule: go when every criterion is met or has a documented, approved risk acceptance with an owner and a date. A no-go is a normal outcome; re-plan rather than lowering criteria silently.

## 5. Hypercare exit criteria (example)
- No open critical or high issues for 5 consecutive business days.
- Ticket volume per active user back within the segment's normal range.
- Activation criterion reached or a dated plan to reach it.
- First value event achieved or scheduled within the agreed window.
- Customer success manager has accepted the handoff.

## 6. Measuring time to first value and activation
Definitions must state start event, end event, population and exclusions.

```python
from datetime import date
from statistics import median, quantiles

def ttfv_days(records):
    """records: list of (signed_date, first_value_date or None). Returns stats for completed ones and count still open."""
    done = [(v - s).days for s, v in records if v is not None]
    open_count = sum(1 for _, v in records if v is None)
    q = quantiles(done, n=10, method="inclusive") if len(done) >= 2 else []
    return {"completed": len(done), "still_open": open_count,
            "median": median(done) if done else None,
            "p90": round(q[-1], 1) if q else None}

if __name__ == "__main__":
    recs = [(date(2026, 1, 5), date(2026, 2, 9)), (date(2026, 1, 12), date(2026, 2, 6)),
            (date(2026, 1, 19), date(2026, 3, 30)), (date(2026, 2, 2), date(2026, 3, 6)),
            (date(2026, 2, 9), None), (date(2026, 2, 16), date(2026, 3, 20))]
    print(ttfv_days(recs))
    # {'completed': 5, 'still_open': 1, 'median': 32, 'p90': 56.0}
```
Customers who have not reached first value are censored, not missing: report how many are still open and how long they have been waiting, or use survival-analysis methods (`statistical-analysis`); dropping them makes TTFV look better than it is.

Choosing an activation definition:
1. List candidate behaviours observable in the first weeks (users active, core workflow runs, integration live).
2. For past cohorts, compare later retention of customers who did and did not meet each candidate.
3. Prefer a definition that separates retained from churned customers, is reached by a meaningful share of customers and can be influenced by onboarding.
4. Treat it as predictive, not proven causal; test changes to onboarding with controlled comparisons where possible.

## 7. Stalled-account rules (example)
| Trigger | Action |
|---|---|
| No customer activity on plan for 10 business days | Lead contacts customer project lead; confirm blockers |
| Two customer-owned milestones missed | Sponsor-level call; re-plan or reduce scope |
| Plan slipped more than 25 percent of planned duration | Steering review; account owner informed |
| Customer requests pause | Record reason and restart date; inform customer success |

## 8. Retrospective questions
- Did the handoff capture every commitment that mattered?
- Which milestones slipped and why (provider, customer, product, data)?
- Which defects escaped to hypercare, and which test would have caught them?
- What should change in the playbook, product or sales qualification?

## 9. Self-serve setup friction audit

For product-led (self-serve) onboarding, walk the setup path as a new user in each main use case and record every step.

| Step | Friction type | Evidence (drop-off, time, support tickets, session recordings) | Disposition |
|---|---|---|---|
| e.g. company size field | field asked before value | 18% abandon on this screen | Defer |

Friction types: a field or question; a context switch (leave the product to find information, check email, install something, ask a colleague); a wait state (approval, verification, data import, provisioning).

Dispositions:
- **Cut:** not needed for the user or the business now. Know why every question is asked; if nobody can say, cut it.
- **Defer:** needed later; ask at the moment it becomes relevant.
- **Default:** pre-fill a sensible value the user can change; use sample data so empty states show what the product looks like in use, clearly marked and easy to remove.
- **Assist:** keep it, but add help, an import, an integration or a human offer at that step.

Related practices:
- **Branch by use case** only when use cases need different first actions; ask one clear question early and route, with a way to switch.
- **Lifecycle messaging by behaviour:** triggered by what the user has or has not done; suppress any nudge for an action already completed; at most one onboarding message per day per user across email and in-app, with in-app preferred while the user is active.
- **Validate against retention.** Treat each change as an experiment: compare activation and the retention measure already used to validate the activation definition (§6) with a holdout or before-and-after design of sufficient size. A change that lifts setup completion but not retention is not a win.
