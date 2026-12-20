# Joiner-mover-leaver access controls

Detailed control design for keeping access aligned with the HR record across the worker lifecycle.

## 1. Control objectives
1. Nobody gets access without an authorised HR (or contractor-sponsor) record.
2. Access matches the current role; old-role access is removed after moves.
3. Leavers lose all access at the defined moment and cannot regain it.
4. Every action is evidenced and every gap is found by reconciliation.

## 2. Authoritative sources by worker category
| Category | Authoritative record | Required fields | Expiry |
|---|---|---|---|
| Employee | HR system hire, change and termination transactions | Worker id, effective datetime, entity, job code, manager, location | None; termination drives removal |
| Fixed-term employee | HR system with contract end | As above plus contract end | End date set at creation |
| Contractor / agency | Contingent workforce record or vendor management system with named internal sponsor | Sponsor, purpose, end date | Mandatory end date; renewal requires sponsor re-approval |
| Service / non-human accounts | Application inventory with named owner | Owner, purpose | Periodic owner attestation |

Rule: an identity that cannot be traced to one of these sources is an orphan and is disabled pending owner confirmation.

## 3. Access profile design
- **Birthright set** by worker category and entity (email, collaboration, intranet, HR self-service).
- **Role profiles** by job family and level or team (for example, Payroll Specialist: payroll system user, payroll shared drive read-write, no vendor master access).
- **Request-based access** for anything else: requester, business justification, resource owner approval, expiry date (for example 90 days for elevated access).
- **Segregation of duties (SoD)** rules checked at grant time. Example conflict pairs in people processes:

| Conflict | Why |
|---|---|
| Create employee in HR and approve own pay change | Ghost employees, unauthorised pay |
| Edit employee bank details and release payroll payment | Payment diversion |
| Maintain vendor master and approve vendor payments | Fictitious suppliers |
| Administer identity system and approve own access | Self-granted privilege |

Where a conflict is unavoidable (small teams), document a compensating control such as an independent review of change logs each payroll cycle.

## 4. Timing targets (set in policy; examples)
| Event | Target | Measure |
|---|---|---|
| Joiner birthright access | Ready by start of day one | Percentage ready by start time |
| Joiner role access | Within 1 working day of start | Median and 90th percentile hours |
| Mover: add new access | By effective date | Percentage on time |
| Mover: remove old access | End of overlap window (for example up to 30 days) | Count of entitlements past window |
| Voluntary leaver | Disabled by end of last working day | Minutes between effective time and disablement |
| Involuntary / high-risk leaver | Disabled at time of notification | Minutes; zero access after meeting |
| Contractor end | Disabled at end date via expiry | Accounts enabled past end date |

Time targets are organisational decisions; they should reflect risk, and the most sensitive systems may need tighter targets.

## 5. Leaver revocation scope
Disabling the directory account is not enough. Include:
- Single sign-on and federated sessions; refresh tokens and persistent sessions revoked.
- Local accounts in applications not connected to single sign-on.
- VPN, remote access, mobile device management enrolment.
- Privileged accounts, password vault entries, shared credentials and API keys known to the person (rotate them).
- Cloud console users, code repositories, personal access tokens, deploy keys.
- Physical access badges, keys, alarm codes.
- Financial authorities: corporate cards, bank mandates, approval delegations, purchase limits.
- External roles: domain registrar, social media and vendor portals administered by the person.

## 6. Reconciliation procedures
Run at least monthly (more often for privileged systems):

| Reconciliation | Logic | Finding |
|---|---|---|
| Leavers vs accounts | Accounts enabled for ids with termination date before today | Late or missed revocation |
| Accounts vs HR active | Enabled accounts whose id is not active in any authoritative source | Orphan or missing feed |
| Movers vs profile | Entitlements not in target profile and not approved exceptions, past overlap | Access creep |
| Contractors vs expiry | Accounts with no end date or end date in the past | Missing expiry control |
| Badges vs HR | Active badges for non-active ids | Physical access gap |
| Payroll vs HR | Paid ids not active in HR (or active without pay) | Ghost or missed payroll change |

Each finding gets: owner, root cause, fix date, and whether it was a control failure (report it) or a known timing difference.

## 7. Access reviews
- Managers re-certify direct reports' entitlements periodically (for example quarterly for privileged or financial systems, semi-annually otherwise).
- Resource owners certify who has access to their system.
- Reviews show entitlement in plain language, last-used date and source of the grant.
- Measure: completion rate, revocation rate, rubber-stamping signals (100% approvals in seconds).

## 8. Legal hold and data handover
- Before deletion, check legal hold, investigation status and retention schedule.
- Transfer files, mailbox and shared resources to the manager or successor with a defined access window.
- Preserve devices of high-risk leavers forensically when counsel or security requests it.
- Delete only after retention period and hold release; record the deletion.
- Retention periods for personnel files and payroll records are jurisdiction-specific; confirm locally.

## 9. Metrics
- Percentage of leavers disabled within target; worst-case delay.
- Count of orphan accounts found per reconciliation and trend.
- Mover entitlements removed versus found in excess.
- Day-one readiness rate for joiners.
- Exceptions open past their fix date.

## 10. Worked example
A month has 42 leavers. Disablement delays (hours after effective time) are known for each. Target: 100% within 8 hours for normal leavers and zero minutes after notification for high-risk leavers. Result: 39 within target, 2 normal leavers at 30 and 52 hours (manual system not connected), 1 high-risk leaver disabled 15 minutes before notification (premature). Actions: connect the manual system or add it to the leaver checklist with owner confirmation; adjust the high-risk runbook so security disables at the agreed signal from the meeting. Compliance rate 39 / 42 = 92.9%.
