# Contract clause review playbook

A structured method for reviewing commercial contracts clause by clause. It supports issue spotting and routing; it is not legal advice. Positions shown are illustrative examples of how a playbook is written, not recommended terms. Each organization's counsel must approve its own playbook per governing law.

## 1. How to read a contract for review

1. Read the definitions first; many risks hide in defined terms ("Losses", "Confidential Information", "Affiliate", "Service Hours").
2. Read the order-of-precedence clause and list every document it ranks, including policies incorporated by URL.
3. Read the operative clauses with the definitions open, then the schedules, then any order form or statement of work.
4. Note cross-references and check they point to the intended clause (renumbering errors are common after redlining).
5. Record each finding with document, clause number and the exact quoted text.

## 2. Deviation classification and rating

| Classification | Meaning |
|---|---|
| Preferred | Matches the playbook's preferred position |
| Fallback | Within an approved fallback; approver named in playbook |
| Outside | Beyond all fallbacks; counsel and senior approval required |
| Missing | Expected protection absent |
| Ambiguous | Wording supports more than one reasonable reading |

Rate each Outside, Missing or Ambiguous item: **severity** (1 low to 4 critical, based on worst credible financial, regulatory, operational or IP consequence) and **likelihood** that the scenario arises in this relationship (1 to 4). Items scoring severity 4, or severity 3 with likelihood 3 or more, are material and go on the issue list for counsel regardless of negotiation fatigue.

## 3. Clause checks

### Parties, recitals and definitions
- Legal names, registration numbers and addresses match the source; correct contracting entity on your side (tax, licensing, data location implications).
- Affiliates' rights to use or benefit are intended and limited.
- Defined terms used consistently; capitalised terms all defined.

### Scope, deliverables and acceptance
- Deliverables specific and measurable; dependencies on your side explicit (customer responsibilities can become excuses for non-performance).
- Acceptance criteria, test period, deemed acceptance rules and what happens on rejection.
- Red flags: deemed acceptance after a very short period, acceptance by use, vague "best efforts" deliverables.

### Price, payment and tax
- Pricing basis, indexation or increase caps, invoicing triggers, payment terms, late-payment interest, disputed-invoice procedure.
- Taxes: who bears which taxes and withholding (jurisdiction-specific; confirm locally with tax advisers).
- Red flags: unilateral price change rights, uncapped expenses, payment before acceptance for high-risk deliverables.

### Service levels and credits
- Measurement definitions, exclusions, reporting and credit calculation (see `service-level-management`).
- Whether credits are the sole and exclusive remedy; termination right for persistent failure.
- Red flags: credits capped at trivial amounts combined with sole-remedy wording.

### Warranties
- What is warranted (conformance to documentation, professional skill, non-infringement, compliance with law, no malicious code), for how long, and the remedy (re-perform, repair, refund).
- Disclaimers of implied terms; some cannot be excluded under certain laws (confirm locally).

### Limitation of liability
- Cap structure: amount or formula, aggregate or per claim, per year or lifetime, mutual or one-sided.
- Exclusions of indirect, consequential, lost profit or data loss; check that losses you most care about (data restoration, regulatory fines where insurable, replacement costs) are not excluded by definition.
- Carve-outs from cap: confidentiality, data protection, IP indemnity, wilful misconduct, fraud, death and personal injury, unpaid fees.
- Compare cap to realistic worst-case scenarios and to insurance coverage.

### Indemnities
- Trigger (third-party claim types), scope of losses, procedure (prompt notice, control of defence, settlement consent, cooperation), exclusions and mitigation remedies (modify, replace, licence, refund for IP claims).
- Whether indemnities sit inside or outside the cap.

### Intellectual property
- Ownership of background IP, foreground or bespoke deliverables, improvements and feedback; licence scope, territory, duration, sublicensing.
- Open-source components and their licence obligations.
- Red flags: assignment of your pre-existing IP; broad licence to your data for the counterparty's product training or analytics.

### Confidentiality
- Definition, exclusions, permitted disclosures, duration (trade secrets may need indefinite protection), return or destruction, compelled disclosure procedure.

### Data protection and security
- Roles of the parties for personal data, processing instructions, sub-processors, international transfers, breach notification timing, assistance obligations, audit rights, deletion at end (route to `privacy-engineering`).
- Security schedule: specific controls, certifications claimed, testing rights, vulnerability and incident handling (route to `security-engineering`).

### Insurance
- Types and minimum amounts, evidence of cover, notification of cancellation; check that cover responds to contractual liabilities.

### Subcontracting, assignment and change of control
- Consent requirements, flow-down of obligations, liability for subcontractors, termination right on change of control of the counterparty.

### Term, renewal and termination
- Initial term, renewal mechanism, notice periods and form; termination for convenience (who, notice, fees); termination for cause (material breach definition, cure period, insolvency triggers).
- Consequences of termination: accrued rights, refunds, survival list, data return, transition assistance and pricing for it.

### Changed circumstances
- Force majeure: event list, whether pandemic, cyber attack, supplier failure or labour action are included, notice, mitigation duty, suspension period and termination right after prolonged events, and whether payment obligations are excused.
- Hardship or price-renegotiation clause and what happens if renegotiation fails.

### Compliance clauses
- Anti-bribery, sanctions and export control, modern slavery or human-rights due diligence, code of conduct, audit and cooperation rights, remediation before termination where appropriate (route to `governance-risk-compliance` and `sustainability-esg`).

### Governing law, disputes and boilerplate
- Governing law and forum or arbitration seat, escalation ladder before formal proceedings, injunctive relief carve-out.
- Notices clause: method, address, deemed receipt (email may not be valid notice).
- Entire agreement, variation (must amendments be signed in writing), waiver, severability, counterparts and electronic signature.

## 4. Issue list format

| # | Clause | Quoted text (short) | Classification | Severity x likelihood | Business impact | Playbook position | Proposed response | Approver | Status |
|---|---|---|---|---|---|---|---|---|---|

Write business impact in operational terms (for example "a 30-day outage would cost about 400k in lost orders; cap is 50k"). Proposed response must come from the approved playbook or read "Counsel to advise".

## 5. Worked example (abridged)

Context: software company buying a customer-support platform. Third-party paper; annual fees 120k; platform will store 1.5M customer support tickets containing personal data.

| # | Clause | Finding | Class | Rating | Route |
|---|---|---|---|---|---|
| 1 | 1.1 "Order" | Order forms take precedence over the agreement | Outside | 3 x 3 | Counsel: reverse precedence |
| 2 | 9.3 | Cap equals fees paid in prior 3 months (about 30k); no data-breach carve-out | Outside | 4 x 2 | Counsel + CFO |
| 3 | 11 | Vendor may use "aggregated customer data" to improve services; aggregation undefined | Ambiguous | 3 x 3 | Privacy + counsel |
| 4 | 14.1 | Auto-renews for 36 months unless notice 120 days before expiry | Fallback (needs procurement approval) | 2 x 4 | Business owner; add calendar reminder |
| 5 | Schedule 2 | SLA 99.5% monthly, credits sole remedy, max 5% of monthly fee | Outside | 3 x 2 | Counsel + service owner |
| 6 | - | No exit assistance or data export format | Missing | 3 x 3 | Counsel; propose playbook exit clause |

The agent prepares this list; counsel decides positions and the business owner decides commercial trade-offs.

## 6. Redline hygiene

- Work on the latest counterparty version; compare against your last sent version to detect unmarked changes.
- One comment per issue, referencing the issue-list number.
- Never accept tracked changes in bulk.
- Keep internal comments out of external versions; check document metadata before sending.

## 7. Affiliate and referral programme terms

Affiliate terms are usually click-through standard terms accepted by many publishers, so review them as a template rather than a single deal. Business rules come from `partnerships-alliances` ([affiliate-programme-design.md](../../partnerships-alliances/references/affiliate-programme-design.md)); check that the terms state them without ambiguity:

- **Commission and attribution:** rate or tier table by reference, attribution window and model, what happens with multiple affiliates or a leaked code, and the right to change rates with notice.
- **Approval, lock and clawback:** commission becomes payable only after a lock period at least as long as the refund or cancellation window; reversal of commission on refunds, chargebacks and fraud, including set-off against future payouts.
- **Prohibited methods:** bidding on brand terms and misspellings, cookie stuffing or forced clicks, self-referral, incentivised clicks, spam, and promotion on prohibited sites; each with the consequence.
- **Disclosure and claims:** the affiliate must disclose the relationship as required by applicable advertising rules and make only approved claims; indemnity for the affiliate's own content.
- **Licence to marks:** limited, revocable, with brand guidelines; ends on termination.
- **Data protection:** roles of each party for tracking data, lawful basis and consent responsibilities, and no transfer of customer data to the affiliate beyond what is needed.
- **Suspension and termination:** right to withhold commission during investigation, notice periods, and treatment of unpaid commission on termination for breach.
- **Tax and payment:** tax forms, currency, threshold, and the affiliate's responsibility for its own taxes.

Rate missing enforcement rights (withholding, reversal, brand-bidding prohibition) as high risk: without them the programme cannot act on evidence of abuse.
