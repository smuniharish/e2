# Prospecting and qualification toolkit

## 1. ICP fit and trigger scoring

Score fit and timing separately; a perfect-fit account with no trigger is a nurture target, while a weak-fit account with a loud trigger is usually a distraction.

### Fit score (0-100)

| Criterion | Weight | Scoring rule (example) | Evidence source |
|---|---|---|---|
| Industry or use case served by current product | 25 | 25 if a referenceable customer exists in the segment, 10 if adjacent, 0 otherwise | Customer list, case studies |
| Size band (employees, revenue, transaction volume) | 20 | 20 inside the band where retained customers cluster, 10 at the edges | Firmographic data |
| Technology environment | 20 | 20 if required integrations are supported, 0 if a blocking platform is used | Public job posts, technology profile |
| Operating geography | 15 | 15 if served with support and legal entity, 0 if not served | Company site |
| Buying model | 20 | 20 if they buy this category centrally, 10 if decentralised | Prior deals, tender history |

Derive weights from your own closed-won and retained customers, not intuition. Re-fit them twice a year by comparing scores of won, lost and churned accounts.

### Trigger score (0-100)

| Trigger | Points | Decay |
|---|---|---|
| New executive in the buying function | 30 | Halve after 90 days |
| Regulation or standard deadline affecting them | 30 | Until deadline |
| Funding, acquisition or expansion announcement | 20 | Halve after 60 days |
| Hiring for roles your product supports | 20 | While posts are open |
| Inbound engagement (demo request, pricing page, event attendance) | 40 | Halve after 14 days |

Cap at 100. Priority tiers: Tier 1 = fit at least 70 and trigger at least 40; Tier 2 = fit at least 70, trigger below 40 (nurture with research-led touches); Tier 3 = fit 40 to 69 (segment-level campaigns only); below 40 = exclude. The cut-offs are starting points; calibrate them on your own outcomes.

## 2. Capacity and pipeline arithmetic

Work backwards from the pipeline target using your own measured rates from the last two or three quarters. Do not borrow industry averages.

```
accepted_opps_needed   = pipeline_target / average_opportunity_value
meetings_held_needed   = accepted_opps_needed / rate(held -> accepted)
meetings_booked_needed = meetings_held_needed / rate(booked -> held)
accounts_to_work       = meetings_booked_needed / rate(worked account -> booked)
```

Illustrative calculation with made-up inputs (replace with your data): target 30 accepted opportunities in a quarter; measured held-to-accepted rate 0.25; measured booked-to-held rate 0.80. Meetings booked needed = 30 / (0.25 x 0.80) = 150. If one SDR can properly research and work 12 Tier 1 accounts per day across 60 working days, that is 720 account-work slots per SDR per quarter, and the team's measured account-to-meeting rate tells you how many SDRs the target implies. If the arithmetic requires volume that breaks quality or contact rules, change the target or the segment, not the rules.

## 3. Outreach structure

Each first-touch message has six parts. Keep it short and factual.

1. Identity: real name, role and company.
2. Relevance: why this person and this organisation, based on real research.
3. Problem hypothesis: one sentence, framed as a question, not an assertion about their business.
4. Proof: one approved, verifiable proof point (customer outcome you have permission to cite, product capability).
5. Ask: a small next step with a clear time cost.
6. Opt-out: a working way to stop further messages, plus required sender details for the jurisdiction.

Example (illustrative):

> Subject: Question about invoice approval after your ERP move
>
> Hello Ms Rivera, I am Sam, an account developer at Example Ltd. Your recent job posting for an accounts payable systems lead mentions a move to a new ERP next year. Teams in that position often ask how to keep approval routing intact during migration. Is that a concern for your team? We helped a mid-sized distributor keep approvals running during a similar move (they agreed to be named on request). If useful, I can share a two-page migration checklist, or we can talk for 15 minutes.
>
> If you prefer not to hear from me again, reply "no thanks" and I will stop. Example Ltd, [postal address].

Sequence guidance: three to five touches over two to four weeks across permitted channels, each adding new value (insight, checklist, relevant question). Stop on reply, opt-out, bounce or out-of-office indicating departure.

## 4. Qualification question bank

Ask open questions; record the answer verbatim or as evidence.

| Area | Questions | Evidence of qualification |
|---|---|---|
| Problem | How do you handle X today? What breaks most often? | Specific, current problem described by the buyer |
| Impact | What does that cost in time, money, risk or customer experience? Who feels it? | Quantified or clearly described consequence |
| Priority and timing | Where does this sit among this year's priorities? What happens if nothing changes for 12 months? | A dated event, deadline or committed initiative |
| Current approach | What have you tried? What do you use now? | Named incumbent or workaround |
| Stakeholders | Who else would be involved in evaluating a change? Who approves spend at this level? | Named roles and process |
| Decision criteria | How would you compare options? | Stated criteria |
| Next step | Would it be useful to bring in [role] for a deeper conversation on [date]? | Calendar commitment from the buyer |

MEDDICC-style fields for complex deals (normally completed by the AE, seeded by the SDR): metrics the buyer cares about, economic buyer, decision criteria, decision process, identified pain, champion, competition.

Disqualify politely when: the buyer states no problem and no foreseeable trigger; the organisation is excluded by ICP or compliance rules; there is no route to an authorised decision maker; the buyer asks not to be contacted.

## 5. Handoff template

| Field | Content |
|---|---|
| Account and contact(s) | Names, roles, verified contact details, consent or lawful basis status |
| Problem and impact | Buyer's words; quantified where possible |
| Trigger and timing | Event and date |
| Current approach and competition | Incumbent, alternatives considered |
| Stakeholders | Known roles; gaps |
| Agreed next step | Meeting date, attendees, agenda agreed with buyer |
| Open questions and risks | What is not yet known |
| Source and research notes | Where facts came from, with dates |

Acceptance rule: the AE accepts or returns within the agreed service level, with a reason code if returned.

## 6. Pre-send compliance checklist (jurisdiction-specific; confirm locally)

- [ ] Recipient's country and type (individual, sole trader, corporate) identified.
- [ ] Lawful basis or consent recorded; existing-customer exception only for similar own products with opt-out offered at collection.
- [ ] Contact data source permitted by its licence and platform terms; no scraping that breaches terms.
- [ ] Suppression list check passed for address and domain.
- [ ] Sender identity truthful; header and subject not misleading.
- [ ] Marketing identification and postal address included where required.
- [ ] Opt-out link or reply mechanism tested and works for the required period.
- [ ] Privacy notice information available at first contact where data were not collected from the person.
- [ ] Any vendor sending on our behalf is contractually bound and monitored.

## 7. Weekly quality review

| Metric | Why it matters | Action trigger |
|---|---|---|
| Positive reply rate by message and segment | Relevance | Rewrite or retire bottom messages |
| Meetings held / booked | Booking quality | Review qualification of no-shows |
| Sales acceptance rate | Fit and qualification quality | Calibrate criteria with AEs |
| Opportunity-to-win rate of SDR-sourced deals | Downstream value | Adjust ICP and scoring |
| Opt-out and complaint rate | Trust and legal exposure | Pause sequence on rising trend |
| Data-provenance sample pass rate | Compliance | Fix source or stop use |

Freshness: legal requirements, platform terms and data-vendor licences change; review quarterly; last reviewed 2026-12.

## 8. Personalisation tiers
Match the research effort to the account's value; never invent personalisation.

| Tier | Accounts | Research per contact | What the message uses |
|---|---|---|---|
| 1. Account-specific | Top target accounts | 15-30 minutes | A specific trigger at the account and the person's role in it, verified from a public or licensed source |
| 2. Segment-specific | Accounts sharing an industry, size and trigger | 3-5 minutes to confirm fit | Segment problem hypothesis and segment proof point; one verified detail about the account |
| 3. Role-specific | Broader ICP list | Fit check only | Role-level problem and proof point; no pretended personal detail |

Record the source of every personal detail used. Fabricated or inferred-as-fact detail ("I saw you are struggling with...") is a misleading claim.

## 9. Sending operations for email
These are deliverability and mailbox-provider requirements; the legal rules and suppression handling are in the SKILL.md rules and section 6 and are not repeated here.
- Authenticate every sending domain with SPF and DKIM, publish a DMARC policy, and align the visible From domain with one of them. High-volume senders to major mailbox providers must have all three.
- Send outreach from a separate subdomain or domain so that problems do not damage the main corporate domain's reputation; it still identifies the company truthfully.
- Include one-click unsubscribe (list-unsubscribe headers) in marketing mail, plus the visible opt-out, and process requests within two days.
- Keep user-reported spam rates well below 0.1% and never let them reach 0.3%; monitor with the mailbox providers' postmaster tools.
- Ramp new domains and mailboxes gradually; set per-mailbox daily limits; spread sends over working hours in the recipient's time zone.
- Verify addresses before first send and remove hard bounces immediately; pause a sequence when bounce or complaint rates rise.
- Keep valid forward and reverse DNS and TLS for sending servers, and keep formatting to standard message formats.

## 10. Follow-up by scenario
Every follow-up adds something new, and every sequence obeys the stop conditions: reply of any kind, opt-out, bounce, departure notice, complaint, or the contact's company becoming a customer or open opportunity owned by someone else.

| Scenario | Timing | Content | Ends when |
|---|---|---|---|
| No reply to first touch | 3-4 touches over 2-4 weeks | New insight, resource or question each time; final message says it is the last | Stop conditions, or last touch sent |
| Opened or clicked but no reply | Do not treat opens as intent (privacy features inflate them) | Same as no reply; do not mention tracking | As above |
| Positive reply, no meeting booked | Within one working day, then once after 3-5 days | Two specific time options and a short agenda | Meeting booked or the person declines |
| Meeting no-show | Same day, then once after a week | Neutral reschedule offer | Rebooked or no response to the second |
| Meeting held, next step agreed | Within one working day | Recap: problem, agreed next step, owner and date | Handoff accepted by account executive |
| "Not now" with a timing | At the stated time, with consent to recontact recorded | Reference the earlier conversation and what has changed | Engaged or declined again |
| Referred to a colleague | Once to the referred person, naming the referrer only with permission | Context of the referral | Reply or stop conditions |

## 11. Call types and agendas
Each call has a written success criterion and ends with a documented next step (date, owner, action) or a documented disqualification reason in the CRM.

| Call type | Success criterion | Minute budget |
|---|---|---|
| Cold call (first contact, about 5 min) | Permission to continue, one problem confirmed or ruled out, meeting booked or clear no | 0:30 identity and reason; 1:00 permission question; 2:00 problem question; 1:00 ask for meeting; 0:30 confirm next step |
| Discovery (about 30 min) | Problem, impact, stakeholders and timing understood well enough to qualify | 2 agenda and time check; 18 problem and impact questions; 5 current process and stakeholders; 3 qualification summary read back; 2 next step |
| Qualification follow-up (about 15 min) | Open qualification gaps closed | 2 recap; 8 gaps; 5 next step and handoff |
| Handoff introduction (about 20 min) | Account executive accepted; buyer agrees to next meeting | 3 introductions and recap; 12 buyer confirms problem and priorities; 5 agreed next step |

Calls follow the same jurisdiction rules as other channels (do-not-call registers, consent for automated calls, recording notices). If the person asks not to be called again, add them to suppression during the call.
