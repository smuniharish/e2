# Lifecycle state machine and clocks

Implementation detail for ticket states, transitions, SLA clocks, auto-close, reopen and audit. The Python below runs on Python 3 with the standard library only and was executed with the shown outputs.

## 1. Transition table

| From | To | Who | Condition / entry action |
|---|---|---|---|
| new | triaged | Triage agent or rule | Type, impact, urgency, priority, service set; first-response clock stops on first meaningful reply |
| new | closed | Triage agent | Duplicate, spam or withdrawn; reason and link to surviving ticket required |
| triaged | in_progress | Assignee | Named owner accepted |
| triaged | closed | Triage agent | Duplicate or withdrawn; reason required |
| in_progress | awaiting_customer | Owner | Specific request sent to customer; resolution clock pauses if entitlement allows; reminder schedule starts |
| in_progress | awaiting_third_party | Owner | Supplier or internal dependency recorded with reference; customer clock keeps running |
| in_progress | triaged | Owner | Wrong queue or wrong classification; reason required; reassignment counter +1 |
| awaiting_customer | in_progress | Rule on customer reply, or owner | Clock resumes |
| awaiting_customer | resolved | Rule | No reply after N business days and reminders sent; resolution code "no response" |
| awaiting_third_party | in_progress | Owner | Dependency answered |
| in_progress | resolved | Owner | Resolution code, customer-readable notes, evidence; resolution clock stops |
| resolved | in_progress | Customer reply or owner | Within reopen window and same issue; reopen counter +1; original resolution clock resumes |
| resolved | closed | Rule or owner | Customer confirmed, or confirmation period elapsed |
| closed | none | - | Terminal. Follow-ups open a new ticket linked to this one |

## 2. Executable state machine
```python
from datetime import datetime, timedelta

TRANSITIONS = {
    "new": {"triaged", "closed"},
    "triaged": {"in_progress", "closed"},
    "in_progress": {"awaiting_customer", "awaiting_third_party", "resolved", "triaged"},
    "awaiting_customer": {"in_progress", "resolved"},
    "awaiting_third_party": {"in_progress"},
    "resolved": {"in_progress", "closed"},
    "closed": set(),
}
REASON_REQUIRED = {("new", "closed"), ("triaged", "closed"), ("in_progress", "triaged")}
REOPEN_WINDOW = timedelta(days=7)

def transition(ticket, to, at, reason=None):
    frm = ticket["state"]
    if to not in TRANSITIONS[frm]:
        raise ValueError(f"illegal transition {frm} -> {to}")
    if (frm, to) in REASON_REQUIRED and not reason:
        raise ValueError(f"{frm} -> {to} requires a reason code")
    if frm == "resolved" and to == "in_progress":
        if at - ticket["resolved_at"] > REOPEN_WINDOW:
            raise ValueError("outside reopen window: create a linked follow-up ticket")
        ticket["reopen_count"] += 1
    if to == "resolved":
        ticket["resolved_at"] = at
    ticket["history"].append((at, frm, to, reason))
    ticket["state"] = to
    return ticket

if __name__ == "__main__":
    t = {"state": "new", "reopen_count": 0, "resolved_at": None, "history": []}
    d = datetime(2026, 12, 1, 9)
    steps = [("triaged", None), ("in_progress", None), ("resolved", None),
             ("in_progress", "fix did not hold"), ("resolved", None), ("closed", None)]
    for i, (to, why) in enumerate(steps):
        transition(t, to, d + timedelta(days=i), why)
    print(t["state"], t["reopen_count"], len(t["history"]))   # closed 1 6
    try:
        transition({"state": "closed", "reopen_count": 0, "resolved_at": None, "history": []},
                   "in_progress", d)
    except ValueError as e:
        print("blocked:", e)                                  # blocked: illegal transition closed -> in_progress
```

Most helpdesk products enforce transitions through workflow configuration rather than code; use this table as the specification and as a test oracle against exported history. Freshness: verify configuration options against the current documentation of the installed ticketing product; last reviewed 2026-12.

## 3. Business-hours SLA clock
```python
from datetime import datetime, timedelta, time

def business_seconds(start, end, opens=time(9), closes=time(17),
                     workdays=(0, 1, 2, 3, 4), holidays=frozenset()):
    """Seconds of [start, end) inside service hours. Naive datetimes in the calendar's time zone."""
    total, day = 0.0, start.date()
    while day <= end.date():
        if day.weekday() in workdays and day not in holidays:
            s = max(start, datetime.combine(day, opens))
            e = min(end, datetime.combine(day, closes))
            if e > s:
                total += (e - s).total_seconds()
        day += timedelta(days=1)
    return total

def sla_elapsed(start, now, pauses, **calendar):
    """Business seconds counted against the target, excluding non-overlapping pause intervals."""
    paused = sum(business_seconds(max(a, start), min(b, now), **calendar)
                 for a, b in pauses if b > start and a < now)
    return business_seconds(start, now, **calendar) - paused

if __name__ == "__main__":
    opened = datetime(2026, 12, 18, 15, 30)                       # Friday
    now = datetime(2026, 12, 22, 11, 0)                           # Tuesday
    pauses = [(datetime(2026, 12, 21, 10, 0), datetime(2026, 12, 21, 14, 0))]
    print(sla_elapsed(opened, now, pauses) / 3600)                # 7.5
```

Clock rules to specify explicitly:
- **Calendar per entitlement**: 24x7 for premium P1, business hours otherwise; holidays by the customer's or the service's region, stated in the contract.
- **Time zone**: store timestamps in UTC; convert to the calendar's zone (including daylight-saving rules) before computing business time. Convert with a time-zone database, not fixed offsets.
- **Start**: creation time on any channel, including out-of-hours email (clock starts accruing at next opening).
- **First response stop**: first human or meaningful automated reply that acknowledges the specific issue; an auto-acknowledgement with only a reference number does not count unless the contract says it does.
- **Resolution stop**: transition to resolved; reopen resumes the same clock from where it stopped.
- **Priority change**: recompute the target either from creation or from the time of change, and document which. Recomputing from creation keeps late-recognised urgency visible as a breach; recomputing from the change avoids penalising the team for information it did not have. Contracts sometimes decide this.
- **Warnings**: alert owners at fixed fractions of the target (for example 50 and 75 percent) and escalate at breach per `support-escalation-management`.

## 4. Auto-close and reminders
- Awaiting customer: reminder after 2 business days, second reminder after 4, auto-resolve with "no response" after 5, then auto-close after the confirmation period. Numbers are examples; publish the actual policy to customers.
- Never auto-close P1 tickets or complaints without a human check.
- Auto-resolve messages explain how to reopen and the window length.
- Bulk rules must be tested on a copy, rate-limited and logged.

## 5. Duplicate, merge and parent/child
- Merge keeps the oldest or most complete ticket as the survivor, copies all communications, links the merged ticket, and notifies affected customers with the surviving reference.
- Mass incidents: one parent linked to the incident record; children receive parent updates automatically; children resolve when the parent resolves, but each child is checked for customer-specific residue before closure.
- Different customers' data must never be merged into one ticket visible to both.

## 6. Audit queries (illustrative SQL)
Generic SQL over a history table `ticket_events(ticket_id, at, from_state, to_state, actor, reason)`. Not executed here; adapt names and dialect and review against the actual schema.

```sql
-- Illegal transitions out of a terminal state
SELECT ticket_id, at, from_state, to_state
FROM ticket_events
WHERE from_state = 'closed';

-- Reopen rate by month of resolution
SELECT date_trunc('month', r.at) AS month,
       COUNT(DISTINCT r.ticket_id) AS resolved,
       COUNT(DISTINCT o.ticket_id) AS reopened
FROM ticket_events r
LEFT JOIN ticket_events o
  ON o.ticket_id = r.ticket_id
 AND o.from_state = 'resolved' AND o.to_state = 'in_progress'
 AND o.at > r.at AND o.at <= r.at + INTERVAL '7 days'
WHERE r.to_state = 'resolved'
GROUP BY 1 ORDER BY 1;

-- Tickets reassigned more than twice
SELECT ticket_id, COUNT(*) AS reassignments
FROM ticket_events
WHERE from_state = 'in_progress' AND to_state = 'triaged'
GROUP BY ticket_id HAVING COUNT(*) > 2;
```

## 7. Ageing and flow measures
- Report open backlog by age band (for example 0-1, 2-3, 4-7, 8-14, over 14 business days) and by priority; name an owner for every ticket in the oldest band.
- Little's Law (average open tickets = arrival rate x average time open) checks consistency: 120 tickets per day arriving with 2.5 days average time open implies about 300 open tickets in a stable period. Large deviations indicate unstable flow or data problems.
- Dwell time per state shows where work waits; high time in triaged means intake or assignment capacity is short; high time in awaiting third party points at supplier management.
- Report medians and 90th percentiles; means hide long tails.

## 8. Test journeys
Run each through every channel before go-live and after workflow changes:
1. Created out of hours on Friday evening; first response Monday; clock shows only business time.
2. Customer pause and reply; clock resumes and reminders cancel.
3. Supplier wait; customer clock keeps running; supplier reference stored.
4. Priority upgraded from P3 to P1 mid-life; target recomputed as documented; breach visible if late.
5. Resolved, customer replies on day 3 with the same issue; reopen increments counter and resumes clock.
6. Resolved, customer replies on day 10; new linked ticket created; original remains closed.
7. Duplicate from a second channel merged; customer notified; history intact.
8. Mass incident parent with 50 children; parent update reaches all; one child with extra issue stays open.
9. Holiday and daylight-saving crossing; elapsed business time correct.
10. Attempted transition from closed; blocked and logged.
