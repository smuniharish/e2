# Interview and testing guide

Templates and worked numbers for the product-discovery workflow steps on instruments, problem research, solution testing and synthesis. Examples are fictional.

## 1. Past-behaviour problem interview (40-50 minutes)

Rules: one interviewer, one note-taker; no demo or pitch; ask about specific past events; follow emotion and workarounds; let silence work; end with referrals.

1. **Consent and context (3 min).** Who you are, purpose, how notes and recordings are used and stored, right to stop or skip, incentive. Confirm consent on record.
2. **Role and environment (5 min).** "Walk me through a normal week. Where does [problem area] fit in?"
3. **Last occurrence (15 min).** "Tell me about the last time you had to [task]." Probe: When was it? What triggered it? Who else was involved? What tools or people did you use? How long did it take? What went wrong? What did it cost - time, money, reputation?
4. **Workarounds and alternatives (8 min).** "What have you tried to make this easier? Why did you stop using it? What do you use now and what do you pay?"
5. **Switching forces (7 min).** Capture four forces for the last change they made (or nearly made):
   - Push: what about the old way became unbearable?
   - Pull: what attracted them to the new option?
   - Anxiety: what worried them about changing?
   - Habit: what kept them on the old way?
6. **Importance and frequency (5 min).** "How often does this happen? If it vanished tomorrow, what would change for you?"
7. **Close (3 min).** "What should I have asked? Who else deals with this?"

Avoid: "Would you use...", "Do you like...", "How much would you pay for...", "Wouldn't it be great if...". Replace with questions about what happened, what they did and what it cost.

Job statement format for synthesis: "When [circumstance], I want to [progress], so I can [outcome]," with functional, emotional and social notes.

## 2. Contextual observation checklist

- Observe the task in the real environment (desk, shop floor, vehicle, home) with permission.
- Record sequence of steps, handoffs, tools, interruptions, workarounds (sticky notes, spreadsheets, copy-paste) and errors.
- Note environment constraints: noise, lighting, gloves, shared devices, connectivity, time pressure.
- Ask clarifying questions at natural breaks, not mid-task.
- Photograph only with consent and never capture third-party personal data.

## 3. Moderated usability test plan

| Element | Content |
|---|---|
| Objectives | Which design decisions this test will inform |
| Participants | Per user group, include assistive-technology users and low digital confidence |
| Tasks | 5-8 realistic scenarios phrased as goals, not instructions ("You need to move tomorrow's appointment to Friday") |
| Success criteria | Per task: completed unaided, completed with help, failed; time on task where relevant |
| Measures | Task success, errors, severity, verbatims, post-task ease rating |
| Moderator script | Neutral prompts: "What are you looking for?", "What would you do next?" |
| Setup | Prototype fidelity, devices, assistive technology, remote or in-person, recording consent |
| Analysis | Issue list with frequency (participants affected) and severity |

Severity scale (example): 4 blocks task completion; 3 causes major delay or error with recovery; 2 minor delay or confusion; 1 cosmetic. Prioritise by severity first, then frequency.

## 4. How many participants? Problem-discovery probability

If a problem affects a proportion p of users, the chance that at least one of n participants encounters it is 1 - (1 - p)^n.

```python
def p_seen(p, n):
    return 1 - (1 - p) ** n

for p, n in [(0.31, 3), (0.31, 5), (0.10, 5), (0.10, 15)]:
    print(p, n, round(p_seen(p, n), 3))
# 0.31 3 0.671
# 0.31 5 0.844
# 0.10 5 0.41
# 0.10 15 0.794
```

Reading: five participants are likely to surface a problem that affects about a third of users, but have only about a 41 percent chance of revealing a problem that affects one in ten. Hence: small rounds per distinct user group, fix what you find, test again; use larger samples for rare but severe problems, for safety-related interfaces, or when you need task-success rates rather than issue discovery. The value of p is unknown in practice; these numbers illustrate the trade-off and are not a guarantee.

Reporting small-sample results: give counts and a Wilson interval. Seven successes in 12 gives roughly 0.32 to 0.81; zero failures in 8 gives an upper bound of roughly 0.32 on the true failure rate - absence of observed failures is not proof of zero.

## 5. Assumption map and experiment cards

Assumption map axes: importance (if wrong, does the idea fail?) by evidence (do we have observed behaviour or only belief?). Test the top-left quadrant first: important and weakly evidenced.

Experiment card example 1 - value (fake door with honest disclosure):
- Assumption: at least some trial users want automated reminders enough to seek them out.
- Test: a "Reminders" menu item shown to 50 percent of new trial accounts for 14 days; clicking opens a message explaining the feature is being considered and inviting optional feedback.
- Metric: share of exposed accounts that click at least once.
- Thresholds (set before launch): proceed if at least 8 percent; stop if below 3 percent; between means run concierge test.
- Ethics: no charge, no misleading promise, privacy notice covers analytics, approved by product owner and privacy contact.

Experiment card example 2 - value (concierge):
- Assumption: clinics will pay for a weekly no-show report.
- Test: produce the report manually for 10 pilot clinics for 4 weeks, then offer it at the intended price.
- Metric: number of clinics that accept a paid offer.
- Thresholds: proceed if at least 4 of 10 accept; stop if 1 or fewer.

Experiment card example 3 - feasibility (technical spike):
- Assumption: calendar data from the three most common clinic systems can be read within acceptable latency.
- Test: two-week spike against sandbox APIs with production-like volumes.
- Thresholds: proceed if all three integrate with acceptable latency and terms allow the use; otherwise reduce scope to supported systems.

Thresholds are judgement calls tied to the business case; write the reasoning down. Use `statistical-analysis` to check whether the sample can distinguish the thresholds before running quantitative experiments.

## 6. Synthesis grid

| Insight | Segment | Participants (of total) | Evidence IDs | Disconfirming evidence | Confidence | Implication |
|---|---|---|---|---|---|---|
| Reception staff reschedule by phone because online changes are unclear | Small clinics | 7 of 12 | P02, P04, P05, P07, P09, P10, P12 | P03 uses online changes daily | Medium | Test a clearer reschedule flow |

Rules: every row links to anonymised evidence; disconfirming cases are recorded, not dropped; confidence reflects sample, consistency and method; implications are hypotheses to test, not requirements.

## 7. Ethics and data handling

- Informed consent covers purpose, recording, storage, retention, who sees data and the right to withdraw.
- Pseudonymise participant IDs at capture; keep the key separately with restricted access.
- Incentives are proportionate and do not coerce; follow organisational and tax rules (jurisdiction-specific; confirm locally).
- Fake doors and pricing tests: honest messaging immediately after the click, no charge, no collection of data beyond the disclosed purpose, prior approval, never for regulated, health, financial-advice or safety contexts.
- Stop a session if the participant becomes distressed; signpost support where relevant.
- Delete raw recordings at the end of the agreed retention period.
