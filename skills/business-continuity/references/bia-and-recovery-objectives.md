# BIA and recovery objectives

Worksheets and procedure for a business impact analysis (BIA), dependency mapping, recovery objective setting and capability gap analysis. Values in examples are illustrative.

## 1. Preparation

- Confirm in-scope products and services and list the processes that deliver each.
- Agree the impact categories and anchored scales with the risk owner (reuse enterprise risk criteria where possible so results are comparable).
- Agree the time points used for impact assessment, for example 1 h, 4 h, 8 h, 24 h, 3 days, 1 week, 2 weeks, 1 month.
- Agree the "unacceptable" threshold, for example impact level 4 in any category.
- Identify process owners and schedule interviews or workshops; send the questionnaire in advance.
- Assume the worst credible timing (peak period, month end, seasonal peak) unless told otherwise, and record the assumption.

## 2. BIA questionnaire (per process)

1. What does the process deliver, to whom, and which products or services depend on it?
2. What are the peak periods and their dates?
3. For each time point, what happens if the process stops completely? Describe financial loss, customer harm, legal or regulatory breach, safety impact, backlog and reputational effect.
4. What legal, regulatory or contractual deadlines apply (filing dates, SLA commitments, licence conditions)?
5. What minimum level of output would be acceptable during disruption (MBCO)?
6. How much data could be lost or re-keyed without unacceptable impact (informs RPO)? Can lost transactions be reconstructed and from what?
7. What people are needed: minimum headcount, key skills, single-person dependencies?
8. Which applications, data stores, devices, records and communications tools are used?
9. Which suppliers, outsourced services, utilities and upstream internal processes are required?
10. What workarounds exist today, how long can they run, and what do they need?
11. After recovery, how long does it take to clear backlog and verify data (work recovery time)?
12. What incidents or near misses have occurred, and what was learned?

## 3. Impact-over-time worksheet

Rate each category at each time point using the approved scale (1 minimal to 5 severe).

Example process: "Customer order fulfilment" for an online retailer, peak season assumed.

| Time without process | Financial | Customer | Legal/regulatory | Operational | Reputation | Max |
|---|---|---|---|---|---|---|
| 1 h | 1 | 1 | 1 | 1 | 1 | 1 |
| 4 h | 2 | 2 | 1 | 2 | 1 | 2 |
| 8 h | 3 | 3 | 1 | 3 | 2 | 3 |
| 24 h | 4 | 4 | 2 | 3 | 3 | 4 |
| 3 days | 5 | 5 | 3 | 4 | 4 | 5 |

With "unacceptable" defined as level 4 in any category, the MTPD is 24 hours (first time point at which any category reaches 4). Record the rationale for each rating, including source data such as daily order value and customer contract terms.

## 4. Deriving objectives

- **MTPD**: from the worksheet, 24 h.
- **Work recovery time**: owner estimates 4 h to reconcile orders and clear backlog.
- **RTO**: must satisfy RTO + WRT <= MTPD with a safety margin; choose 12 h, leaving 8 h margin for detection, decision and invocation.
- **RPO**: orders cannot be reconstructed after about 15 minutes because payment confirmations are not retained by the gateway beyond the session; RPO 15 min.
- **MBCO**: 70% of normal order volume, priority to orders already paid.

Approval: the product owner and the continuity sponsor sign off objectives; record the date and the authority.

## 5. Dependency mapping

| Dependency | Type | Needed within | Required RPO | Current capability (measured) | Evidence | Gap |
|---|---|---|---|---|---|---|
| Order database | Application/data | 12 h | 15 min | Restore 6 h, replication lag under 1 min | Restore test 2026-10 | None |
| Warehouse management system (SaaS) | Supplier | 12 h | 15 min | Supplier states 24 h RTO in contract | Contract schedule | 12 h gap |
| Pick-and-pack staff (min 40) | People | 12 h | n/a | Cross-trained pool of 25 | Training records | 15 people |
| Warehouse site | Premises | 12 h | n/a | No alternate site | n/a | Site single point of failure |
| Payment gateway | Supplier | 1 h (orders cannot be taken) | 0 | Two gateways, automatic routing | Failover test 2026-08 | None |

A dependency's recovery time must not exceed the activity's RTO. Where measured capability is missing, record "unknown" and treat it as a gap until tested.

## 6. Gap treatment options

| Gap | Options | Decision record |
|---|---|---|
| Supplier RTO 24 h vs needed 12 h | Negotiate tighter commitment with evidence of supplier testing; manual pick-list export as workaround; second provider for critical function | Cost, residual risk, approver |
| Staff shortfall | Cross-train additional 15 people; agency agreement with call-off time; reduce MBCO temporarily | |
| Single site | Overflow agreement with third-party logistics provider; split inventory; accept with authority and expiry | |

Never adjust the objective to match capability without revisiting the BIA and obtaining approval.

## 7. Aggregation across processes

- Build a recovery priority list ordered by RTO, then by MTPD, then by number of dependent services.
- Look for shared dependencies: one system, supplier or site supporting many prioritized activities is a concentration risk; escalate it as one risk with the combined impact.
- Check people constraints: the same specialists may be needed by several plans at once during a wide-area event.
- Feed technology RTOs and RPOs to the disaster recovery programme as requirements; obtain the recovery tier and test schedule back.

## 8. Quality checks before sign-off

- Each prioritized activity has a rationale for every rating with data sources.
- Peak-period assumption stated.
- RTO + WRT <= MTPD for each activity; dependency RTO <= activity RTO.
- RPO is backed by the ability to reconstruct or tolerate lost data, not by backup frequency alone.
- Measured capability dates are within the review cycle (for example last 12 months).
- Owners have reviewed and approved; disagreements and assumptions recorded.

## 9. Review triggers

Reorganization, new or retired product, new system or supplier, site change, merger or acquisition, regulatory change, significant incident, and at least annually for prioritized activities.
