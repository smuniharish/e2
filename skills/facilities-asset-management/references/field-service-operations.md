# Field service operations

Load this reference when maintenance, installation or repair work is carried out by mobile technicians at customer or remote sites: scheduling and dispatch, appointment windows, van stock, first-time fix, no-access visits and completion evidence. On-site work management within a facility is covered in [criticality-and-maintenance-strategy.md](criticality-and-maintenance-strategy.md) sections 5 and 6; customer-facing case handling in `customer-support`; parts replenishment in `inventory-management`; service contracts and entitlements in `service-management`. Target figures below are examples to calibrate against the organisation's own baseline and contracts, not industry standards.

## 1. Work-order types

| Type | Trigger | Planning horizon | Key data to capture at creation |
| --- | --- | --- | --- |
| Break/fix (corrective) | Customer report, alarm or remote monitoring | Hours to days, set by contract response time | Asset id, symptom, safety impact, entitlement, access details |
| Installation or commissioning | Sale or project milestone | Weeks | Site readiness checklist, equipment delivered, permits, customer contact |
| Preventive maintenance | Calendar, usage meter or condition trigger | Weeks; batch by area | Task list, parts kit, last visit findings |
| Inspection or compliance check | Regulation, warranty or contract | Fixed due dates | Inspection standard, certificate required, due date and tolerance |

Check entitlement (warranty, contract, billable) at creation, not after the visit, so the technician knows whether to proceed, quote or decline.

## 2. Choosing a dispatch model

| Model | How it works | Fits | Watch for |
| --- | --- | --- | --- |
| Centralised manual | Dispatcher assigns each job | Small teams, complex judgement | Dispatcher bottleneck, inconsistent decisions |
| Zone or territory | Technicians own an area | Dense, stable demand | Idle time in quiet zones, overload in busy ones |
| Self-dispatch | Technicians pick from a qualified queue | Experienced, trusted teams | Cherry-picking easy or lucrative jobs; add rules for ageing jobs |
| Optimised scheduling | Software assigns by skills, location, parts, time windows and priority | Larger fleets, many constraints | Garbage-in: wrong durations or skills data produce bad schedules |
| Hybrid | Optimiser proposes, dispatcher adjusts exceptions | Most mid-size operations | Record manual overrides and their reasons to improve the model |

Whatever the model, assign only technicians with the required skill, certification and (for hazardous work) current permits and training records. Subcontractors need the same checks, plus insurance and induction, verified before the first job.

## 3. Appointment windows and customer notification

- Offer windows the schedule can keep. Narrow them as the day progresses: window at booking, narrower window the day before, live estimated arrival when the technician is on the way.
- Notify the customer at booking, the day before (with a confirm or reschedule option), when the technician sets off, and on completion. Use the customer's chosen channel and keep messages free of unnecessary personal data.
- Include travel buffers based on actual historic travel time by area and time of day, not straight-line distance.
- Priority bumps: define which jobs may displace booked appointments (for example safety-critical or contract-critical faults), who approves, and how the displaced customer is told and rebooked.

## 4. Van stock and parts

| Policy | Description | When to use |
| --- | --- | --- |
| Standard kit | Same list in every van | Homogeneous installed base |
| Customised by technician or area | Stock reflects installed base and history in the area | Mixed equipment by region |
| Dynamic | Kit per day from that day's jobs, picked at the depot or delivered to a locker | High-value parts; predictable job content |

- Replenish van stock from parts consumed on closed work orders; count vans periodically and reconcile differences.
- For break/fix calls, predict likely parts from the symptom and asset history; check availability before dispatch.
- Link critical spares and insurance spares to the spares policy in the criticality reference.

## 5. First-time fix and repeat visits

- **First-time fix rate:** share of jobs resolved in one visit without a return. Define the denominator (exclude jobs where the customer cancelled or the work was deliberately phased) and keep the definition fixed. Example target to calibrate: 80 to 90 %.
- **Repeat visit:** a return to the same asset for the same problem within a defined period (for example 30 days). Track separately from first-time fix; a high repeat rate means the fix did not address the cause.
- Classify every failed first-time fix: part not on van, wrong skill, misdiagnosis at booking, access issue, customer-side issue, or further fault found. Act on the largest category.
- **On-time arrival:** share of visits arriving inside the promised window. Example target to calibrate: 90 to 95 %.

## 6. No-access and aborted visits

Define a standard procedure so no-access visits are fair and billable where the contract allows:

1. On arrival, attempt contact by phone and message; record times.
2. Wait a defined period (for example 15 minutes) while continuing attempts.
3. Record evidence: timestamped arrival location, photo of the site entrance where lawful and appropriate, contact attempts.
4. Leave a notice if appropriate, close the visit as no access with the reason, and offer a rebooking.
5. Apply any no-access charge only as the contract permits.

## 7. Mobile app and completion evidence

- The technician app must work offline: job details, asset history, manuals, forms and parts usage captured without signal and synchronised later, with conflict handling.
- Completion record: arrival and departure times, work done, failure codes (problem, cause, remedy), parts used, measurements, photos of the completed work, customer signature or acknowledgement, follow-up work raised.
- Safety: lone-worker check-ins where required, hazard reporting, and a rule that unsafe sites are left and escalated rather than worked.

## 8. Weekly review

Review first-time fix, repeat visits, on-time arrival, jobs per technician-day, travel share of the day, parts-caused failures, no-access rate, backlog by age and priority, and customer feedback after visits. Investigate trends by area, technician group, asset type and contractor.

## 9. Failure modes

- Windows promised that the schedule cannot meet, followed by repeated rescheduling.
- Measuring first-time fix without a fixed definition, so the figure improves by reclassification.
- Dispatching technicians without the right parts or certification.
- No-access visits with no evidence, leading to disputes and unrecoverable cost.
- App that fails without signal, so records are completed from memory at the end of the day.
- Subcontractors sent to site without checks on competence, insurance or safety induction.
