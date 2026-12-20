# SLA, SLO and OLA templates

Templates and procedures for writing service level commitments that can be measured unambiguously and are backed through the delivery chain. Commercial and legal terms are illustrative; agreements require review by counsel and finance before signature.

## 1. Agreement layers

| Layer | Parties | Purpose | Typical strictness |
|---|---|---|---|
| SLO | Internal (service team) | Engineering target and decision tool | Strictest |
| OLA | Internal teams | Commitments between teams that support the SLA | At least as strict as needed for the SLA |
| Underpinning contract | Organization and supplier | External support commitments | Must support the SLA chain |
| SLA | Provider and customer | External commitment with remedies | Looser than SLO |

Rule of thumb: SLA target < SLO target < measured typical performance.

## 2. SLA structure

1. **Parties, term and scope**: services covered and excluded, locations, user populations.
2. **Service description**: functions, components, service hours, support hours, channels.
3. **Definitions**: availability, incident, priority levels, business hours, maintenance window, customer-caused failure, force majeure.
4. **Service levels**: table of metrics with target, window and measurement method reference.
5. **Measurement and reporting**: data source, frequency, report contents, customer access, dispute period.
6. **Exclusions**: precise and bounded (see section 4).
7. **Customer responsibilities**: contact points, timely information, supported configurations, access.
8. **Support and escalation**: priority matrix, response and resolution targets, escalation contacts.
9. **Remedies**: service credits, caps, claim procedure, chronic-failure triggers, termination rights (legal review).
10. **Governance**: service reviews, change control for the SLA, continual improvement.
11. **Dependencies and assumptions**.

## 3. Measurement specification template

| Field | Example |
|---|---|
| Metric | Monthly availability of the order API |
| Valid events | All HTTPS requests to /orders endpoints from authenticated customers, excluding requests rejected for invalid input (4xx except 408 and 429) |
| Good events | Valid requests returning a non-5xx response within 10 seconds |
| Measurement point | Load balancer logs at the edge |
| Aggregation | Good / valid over the calendar month (UTC) |
| Time-based alternative | A minute is unavailable if the 1-minute success ratio is below 95% with at least 100 valid requests; minutes with fewer requests use synthetic probe results |
| Exclusions applied | Scheduled maintenance announced at least 5 business days ahead, up to 4 hours per month, outside customer business hours |
| Data gaps | Periods with missing logs are counted as available only if synthetic probes succeeded; otherwise unavailable |
| Target | 99.9% |
| Rounding | Report to two decimal places; no rounding up to meet a target |
| Owner | Service owner, order platform |

Write two or three worked examples (a full outage, a partial error spike, a maintenance window overrun) into the annex so both sides compute identical results.

## 4. Exclusions that hold up

Good exclusions are:
- **Specific**: name the cause category (planned maintenance, customer-caused, third-party networks outside provider control, force majeure).
- **Bounded**: maximum hours per period for maintenance; notice requirements.
- **Evidenced**: notices, incident records with root-cause attribution.
- **Not self-serving**: provider's own suppliers are normally the provider's responsibility unless explicitly agreed.

Beware exclusions such as "any event outside reasonable control" without a definition; they render commitments unverifiable.

## 5. Priority and support targets

| Priority | Definition | Response | Restore or workaround | Updates |
|---|---|---|---|---|
| P1 | Service unavailable or critical function unusable for many users; no workaround | 15 min, 24x7 | 4 h | Every 30 min |
| P2 | Major degradation or critical function impaired for some users | 1 h, 24x7 | 8 h | Every 2 h |
| P3 | Minor function impaired; workaround exists | 4 business h | 3 business days | Daily |
| P4 | Question or cosmetic issue | 1 business day | Next release or agreed plan | On change |

Define how clocks pause (waiting on customer), whether targets are measured per ticket or as a percentage achieved per month (e.g. 95% of P2 responses within 1 h), and who sets priority.

## 6. Service credits

Example tiered credit schedule (illustrative):

| Monthly availability | Credit (% of monthly fee for affected service) |
|---|---|
| >= 99.9% | 0 |
| 99.0% to < 99.9% | 10 |
| 95.0% to < 99.0% | 25 |
| < 95.0% | 50 |

Terms to settle (with counsel): whether credits are the sole and exclusive remedy, monthly cap, claim window and method, whether credits are paid or offset, chronic failure (for example breach in 3 of any 6 consecutive months gives a termination right), and interaction with liability caps.

## 7. Breach procedure

1. Detect from automated SLI reports or customer claim.
2. Verify against the measurement specification; record data and calculation.
3. Notify customer per SLA; acknowledge claims within the agreed period.
4. Calculate credit and obtain finance approval; never apply credits without authorization.
5. Run root cause analysis for the underlying incidents (see `root-cause-analysis`, `incident-management`).
6. Agree corrective actions and track them in the service review.
7. Check whether supplier contracts give recovery rights and pursue through `vendor-management`.

## 8. OLA template

| Field | Content |
|---|---|
| Supported SLA(s) | Customer-facing service and metric |
| Providing team | Name, on-call contact |
| Receiving team | Name |
| Service provided | E.g. database platform, identity, network |
| Commitments | Availability, response to escalations, change notice, restore times |
| Measurement | Same discipline as SLA measurement specification |
| Dependencies | Further OLAs or contracts |
| Review | Cadence and forum |
| Escalation | Management chain for disputes |

OLAs have no financial remedies; enforcement is through governance and escalation, so make performance visible.

## 9. Alignment matrix

For each customer SLA metric, list each dependency, its commitment and whether the chain supports the SLA.

| SLA metric | Dependency | Commitment | Type | Supports SLA? | Decision |
|---|---|---|---|---|---|
| Order API 99.9% monthly | Cloud region compute | 99.99% | UC | Yes | |
| | Managed database | 99.95% | UC | Yes, with margin | |
| | Identity team | 99.9% | OLA | No (serial chain below 99.9% when combined) | Add cached token validation; renegotiate to 99.95% |
| P1 response 15 min | Supplier L3 support | 1 h response | UC | No for supplier-caused P1s | Upgrade supplier support tier |

Composite calculations are in [Service metric calculations](service-metric-calculations.md).

## 10. Service review agenda

1. Performance vs targets for the period and trend.
2. Major incidents, root causes and action status.
3. Customer satisfaction and complaints.
4. Changes delivered and upcoming, including maintenance plans.
5. Capacity and risk outlook.
6. Supplier and OLA performance.
7. Improvement plan and decisions on target changes.
8. Agreement changes required (through change control).
