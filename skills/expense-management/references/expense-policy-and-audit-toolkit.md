# Expense policy and audit toolkit

Depth for `expense-management`: a policy skeleton, control matrix, analytic test library with tested code, sampling, card reconciliation and KPIs. Amounts are illustrative; set limits from cost data, market rates and local rules (jurisdiction-specific; confirm locally).

## 1. Policy skeleton
| Section | Content to decide |
| --- | --- |
| Principles | Business purpose, reasonableness, evidence, timeliness, honesty; employees should neither gain nor lose |
| Roles | Claimant, approver, finance reviewer, card administrator, policy owner, exception authority |
| Pre-approval | Travel, events, hospitality above threshold, gifts, training, any public-official hospitality |
| Travel | Booking channel, class of travel by duration, hotel caps by city tier, car rental and insurance, rail vs air |
| Meals and per diem | Actual cost caps or day rates; reductions when meals are provided; alcohol rules |
| Mileage | Rate source, evidence of distance, commuting exclusion, vehicle insurance requirement |
| Hospitality and gifts | Attendee names and organisations, register thresholds, anti-bribery links |
| Non-reimbursable | Fines, personal items, family travel, upgrades without approval, loyalty-point conversions |
| Evidence | Itemised receipt, tax invoice where reclaim is intended, missing-receipt declaration limits |
| Deadlines | Submission within N days; card reconciliation by statement date + N |
| Cards | Eligibility, limits, merchant-category blocks, personal use prohibited or recovery rule, cancellation on leaving |
| Non-compliance | Rejection, recovery, card suspension, escalation to HR for repeated or deliberate breaches |
| Exceptions | Who may approve, how recorded, periodic review |
| Privacy | Minimum data, restricted access, retention period |

## 2. Control matrix
| ID | Risk | Control | Type |
| --- | --- | --- | --- |
| EX-01 | Ineligible or excessive claims | System policy checks at submission; manager approval | Preventive |
| EX-02 | Self- or subordinate approval | Workflow enforces approval hierarchy; independent route for executives | Preventive automated |
| EX-03 | Duplicate reimbursement | Cross-source duplicate test (claims and card, claim and claim) | Preventive + detective |
| EX-04 | Fabricated or altered receipts | Image and metadata checks, sample audit, analytics | Detective |
| EX-05 | Card personal use | Merchant-category blocks; monthly reconciliation; recovery | Preventive + detective |
| EX-06 | Leaver card misuse | Card cancellation step in offboarding | Preventive |
| EX-07 | Invalid tax reclaim | Tax-invoice evidence rule at line level | Preventive |
| EX-08 | Bribery through hospitality | Pre-approval and gifts register; review of public-official spend | Preventive + detective |
| EX-09 | Reimbursement to wrong bank account | Bank details from HR master with change verification | Preventive |
| EX-10 | Unrecorded liabilities | Period-end accrual for unsubmitted card spend | Detective |

## 3. Analytic test library
Run on the full population each period; record parameters and counts.

| Test | Logic |
| --- | --- |
| Duplicates | Same employee, amount and date across claims and card lines; same receipt image hash |
| Split transactions | Same employee, merchant and day; each line under the limit, total above |
| Weekend and holiday spend | Spend on non-working days without travel record |
| Round amounts | Cash claims in exact round amounts |
| Just under limit | Clusters of claims within a small band below a category cap |
| Mileage reasonableness | Claimed distance vs mapped route; mileage on days with flight or leave |
| Leave overlap | Expenses on dates of recorded leave |
| Merchant risk | High-risk merchant categories (entertainment, cash-like) |
| Approver patterns | Approval time under seconds; approvers with zero rejections over many claims |
| Late submissions | Claims for spend older than the deadline |

Tested implementation of the split-transaction test and a reproducible risk-based sample:

```python
from collections import defaultdict
from decimal import Decimal


def split_transactions(lines, limit: Decimal):
    """lines: dicts with employee, merchant, date, amount (Decimal).
    Flags same employee + merchant + date where each line is under the limit but the total exceeds it."""
    groups = defaultdict(list)
    for ln in lines:
        groups[(ln["employee"], ln["merchant"].strip().lower(), ln["date"])].append(ln)
    hits = []
    for key, items in groups.items():
        total = sum(i["amount"] for i in items)
        if len(items) > 1 and total > limit and all(i["amount"] <= limit for i in items):
            hits.append((key, len(items), total))
    return hits


def risk_sample(claims, seed: int, n_random: int, high_value: Decimal):
    """All claims at or above high_value plus a reproducible random sample of the rest."""
    import random
    certain = [c for c in claims if c["amount"] >= high_value]
    rest = sorted((c for c in claims if c["amount"] < high_value), key=lambda c: c["id"])
    rng = random.Random(seed)
    return certain + rng.sample(rest, min(n_random, len(rest)))
```

On a sample with two same-day hotel lines of 450 and 400 against a 500 limit (merchant names differing only by letter case or leading/trailing spaces; internal spacing or punctuation differences need extra normalisation), the split test flags one group totalling 850. The sampler returns every claim at or above the high-value threshold plus a seeded random selection of the rest, so a reviewer can reproduce the sample from the seed.

## 4. Sampling approach
- Stratify: all items above a high-value threshold, all analytic hits, plus a random sample of the remainder.
- Record seed, population count and total, strata and selection so the sample can be re-performed.
- Increase the sample for employees or approvers with prior findings; reduce for consistently clean populations under an approved rule.
- Evaluate each item: evidence, business purpose, policy compliance, coding, tax evidence, approval. Classify the outcome and project error rates cautiously; a sample is not proof of absence.

## 5. Corporate card reconciliation
1. Load the issuer statement; confirm statement total equals the sum of transactions loaded.
2. Match transactions to submitted expense lines; classify remaining items as unsubmitted, disputed with issuer, or personal.
3. Chase unsubmitted items with reminders; suspend cards after the policy deadline.
4. Recover personal spend via the agreed route (repayment or payroll deduction only where lawful and consented; jurisdiction-specific; confirm locally).
5. Reconcile the card liability or clearing account to the issuer balance at month end; accrue unsubmitted spend.
6. Review card limits, inactive cards and leavers quarterly.

## 6. Findings log
Record for each finding: claim or transaction ID, test or sample source, issue, amount, evidence, employee communication, outcome (corrected, recovered, accepted exception, escalated), approver and date. Route suspected deliberate misconduct to the fraud or HR channel without confronting the person.

## 7. KPIs
| KPI | Formula |
| --- | --- |
| Policy compliance rate | Claims passing audit without correction / claims audited |
| Cycle time | Reimbursement date - submission date (median) |
| Unsubmitted card spend | Value and age of card lines not submitted after deadline |
| Recovery value | Amounts recovered from findings in period |
| Pre-approval compliance | Pre-approval-required items with approval / such items |
| Booking-channel adoption | Travel booked through approved channel / total travel spend |
