# Timesheet and expense controls

Working detail for the `time-and-expense-management` skill. Thresholds below are illustrative defaults to adapt; legal limits, allowance rates and retention periods are jurisdiction-specific and must be confirmed locally. Freshness: mileage and per-diem rates change, usually yearly; last reviewed 2026-12.

## 1. Timesheet validation rules

| Id | Rule | Type |
|---|---|---|
| T1 | Project and task code exists, is open and the person is assigned | Hard stop |
| T2 | Date within the open period; not after today | Hard stop |
| T3 | Daily total above 0 and at most 24 | Hard stop |
| T4 | Daily total above the configured daily threshold (for example 10 hours) | Warning to approver and HR report |
| T5 | Weekly total above the configured weekly threshold (for example 48 hours) | Warning; working-time review |
| T6 | Time on a day with approved full-day leave or public holiday | Warning; confirm |
| T7 | Billable code used by a role not on the rate card for the project | Hard stop |
| T8 | Submitted after deadline | Flag in compliance report |
| T9 | Approver equals submitter, or approver reports to submitter | Hard stop |
| T10 | Change after lock | Only via audited adjustment with reason and approval |

Weekly 48 hours and 8 hours a day are the long-standing international benchmarks for normal working hours, and international standards require records of additional hours; national law and agreements set actual limits, averaging periods, rest and overtime pay. Do not truncate recorded hours to fit any threshold.

## 2. Expense validation rules

| Id | Rule | Type |
|---|---|---|
| E1 | Category allowed by policy; personal items excluded | Hard stop |
| E2 | Receipt attached above receipt threshold; itemised for meals and hotels | Hard stop (missing-receipt declaration below limit) |
| E3 | Amount within category or location limit | Warning; approver justification |
| E4 | Same claimant, merchant, amount and date as another claim or card transaction | Hard stop pending review |
| E5 | Several claims on one day just below an approval threshold (possible split) | Warning; audit report |
| E6 | Transaction date outside travel dates, on leave days or after termination | Warning |
| E7 | Submitted later than the policy deadline (for example 60 days) | Warning or reject per policy |
| E8 | Foreign currency without card-converted amount or approved rate source | Hard stop |
| E9 | Entertainment without attendees and business purpose | Hard stop |
| E10 | Approver within delegation limit and not the claimant | Hard stop |

## 3. Runnable checker (illustrative)

```python
from collections import defaultdict
from datetime import date
time=[('A','2026-03-02',9.5,'P1'),('A','2026-03-03',11,'P1'),('A','2026-03-04',10,'P1'),
      ('A','2026-03-05',10,'P1'),('A','2026-03-06',9,'P1'),('B','2026-03-02',8,'PX')]
open_codes={'P1'}; DAY,WEEK=10,48
issues=[]; week=defaultdict(float)
for who,d,h,code in time:
    if code not in open_codes: issues.append((who,d,'T1 invalid code'))
    if not 0<h<=24: issues.append((who,d,'T3 hours out of range'))
    elif h>DAY: issues.append((who,d,'T4 daily hours above threshold'))
    week[(who,date.fromisoformat(d).isocalendar()[1])]+=h
for (who,wk),h in week.items():
    if h>WEEK: issues.append((who,f'week {wk}',f'T5 weekly {h} h above threshold'))
claims=[(1,'A','2026-03-02','Cafe X',42.0),(2,'A','2026-03-02','Cafe X',42.0),
        (3,'B','2026-03-03','Hotel Y',249.0),(4,'B','2026-03-03','Hotel Y',248.0)]
seen={}
for cid,who,d,m,amt in claims:
    k=(who,d,m,amt)
    if k in seen: issues.append((who,d,f'E4 duplicate of claim {seen[k]}'))
    seen.setdefault(k,cid)
LIMIT=250; byday=defaultdict(list)
for cid,who,d,m,amt in claims: byday[(who,d)].append(amt)
for (who,d),a in byday.items():
    if len(a)>1 and all(x<LIMIT for x in a) and sum(a)>=LIMIT:
        issues.append((who,d,f'E5 possible split total {sum(a)}'))
for i in issues: print(i)
print('utilisation',round(128/160*100),'% realisation',round(17280/(128*150)*100),'%')
print('fx',round(180.00*1.0850,2),'mileage',round(212*0.45,2))
```

Expected output:
```
('A', '2026-03-03', 'T4 daily hours above threshold')
('B', '2026-03-02', 'T1 invalid code')
('A', 'week 10', 'T5 weekly 49.5 h above threshold')
('A', '2026-03-02', 'E4 duplicate of claim 1')
('B', '2026-03-03', 'E5 possible split total 497.0')
utilisation 80 % realisation 90 %
fx 195.3 mileage 95.4
```

Claimant B's two hotel charges differ by one unit, so exact-match duplicate logic misses them while the split rule catches them; combine rules rather than relying on one. Real systems also compare card feeds with out-of-pocket claims and use fuzzy matching for merchant names.

## 4. Approval matrix (template)

| Item | Approver | Second approval |
|---|---|---|
| Timesheet | Line or project manager (not self, not subordinate) | HR for working-time warnings |
| Expense up to policy limits | Line manager | none |
| Expense above limit or policy exception | Line manager | Budget holder or finance |
| Senior executive claims | A peer or the board-designated approver, not a subordinate | Periodic review by audit committee or delegate |
| Travel pre-approval (international, high cost) | Budget holder | Travel desk |

## 5. Expense policy template headings

Purpose and scope; principles (business necessity, reasonable cost, honesty); booking channels; travel class rules; accommodation and meal limits by location band; per diems; mileage; entertainment and gifts (anti-bribery limits, register); ineligible items; receipts and evidence; foreign currency; corporate cards (personal use prohibited or repayable, statements, loss); submission deadlines; approval; audits and consequences; data protection and retention; exceptions process.

## 6. Foreign-currency and mileage examples

- Card claim: the card provider converted EUR 180.00 at 1.0850, so reimburse or record 195.30 in the home currency as charged, plus any card fee if policy allows. Out-of-pocket cash: use the policy rate source (for example a central bank or the company treasury rate for the transaction date) and record the source.
- Mileage: 212 business kilometres at an illustrative 0.45 per kilometre = 95.40. Commute distance is normally excluded; the rate and tax-free limits are jurisdiction-specific.

## 7. Metrics

| Metric | Definition | Example |
|---|---|---|
| Utilisation | Billable hours / available hours (state definition) | 128 / 160 = 80% |
| Realisation | Billed value / (billable hours x standard rate) | 17,280 / 19,200 = 90% |
| Timesheet compliance | Timesheets submitted on time / due | target set by policy |
| Approval cycle time | Median days from submission to approval | |
| Excess-hours incidents | Person-weeks above weekly threshold | trend by team |
| Policy exception rate | Claims with exceptions / total claims | |
| Recovery | Amounts recovered after audit | |

Utilisation targets should not push people into unrecorded or excessive hours; report excess hours next to utilisation.

## 8. Post-approval assurance

- Full-population analytics each period for E4, E5 and E6 patterns.
- Risk-based sample: high-value, exceptions, senior staff, new joiners and leavers, categories with history of issues. For control testing sample sizes, see the `internal-audit` skill.
- Document each review: item, test, result, follow-up, owner. Treat outcomes fairly: give the claimant a chance to explain before recovery; separate honest mistakes from suspected misconduct; escalate suspected fraud.

## 9. Privacy and monitoring

- Collect only fields needed (no free-text health or family details; ask for attendees' names only where required for entertainment or anti-bribery checks).
- Role-based access: approvers see their team; finance sees what reimbursement and audit need.
- Retention aligned to tax and employment record requirements, then deletion.
- Before introducing activity tracking, location tracking or screenshots: written purpose, necessity test, less intrusive alternatives, impact assessment, consultation with workers or their representatives where required, clear notice, and legal review.
