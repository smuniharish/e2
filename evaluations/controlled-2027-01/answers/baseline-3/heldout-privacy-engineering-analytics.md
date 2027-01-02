# Clickstream to a US analytics vendor: risk assessment and minimised design

## Bottom line
The proposal as described should **not ship**. The data is **personal data** under GDPR: unsalted SHA-256 of a user ID is pseudonymised at best and trivially reversible. It includes **credentials** (password-reset tokens) and directly identifying emails, and the indefinite retention breaches storage limitation. Sending it to a US vendor adds international transfer obligations. A compliant funnel analysis is achievable with much less data.

## Risk assessment

### Why this is not anonymised
- An **unsalted SHA-256 of a user ID** is deterministic. Anyone with the ID space (sequential IDs, UUIDs held elsewhere, emails) can build a lookup table. The hash is also a stable cross-dataset identifier. Under GDPR Recital 26 and the EDPB/Article 29 guidance, hashing is pseudonymisation, and the data remains personal data.
- Even with perfect hashing, **IP address, device ID, full URLs and behavioural sequences** single out individuals and are identifiers or online identifiers in their own right.

### Specific risks
| Issue | Risk |
|---|---|
| **Password-reset tokens in URLs** | A security incident in itself. Anyone with vendor access (or a vendor breach) can take over accounts while the tokens are valid. The tokens also leak through logs, Referer headers and browser history. |
| **Emails in query strings** | Direct identifiers sent to a third party; contradicts the anonymisation claim; possibly special-category inferences from the URLs (health or finance pages). |
| **IP address and device ID** | Personal data; device ID/ad ID access is subject to **ePrivacy (cookie) consent** in the EU. IP gives approximate location. |
| **Indefinite retention** | Violates storage limitation (Art. 5(1)(e)) and increases breach impact. |
| **US vendor** | Chapter V transfer: requires the **EU-US Data Privacy Framework** (check the vendor's certification) or SCCs plus a transfer impact assessment. Also US state laws (CCPA/CPRA "sale/share" if the vendor uses the data for its own purposes; opt-out rights; contract terms). |
| **Lawful basis and transparency** | Analytics on EU users generally needs consent for the non-essential tracking (ePrivacy), and the privacy notice must disclose the vendor and purposes. |
| **Vendor role** | Must be a processor with an Art. 28 DPA and no own-purpose use (no model training, no cross-customer profiling), or the risk profile changes to a controller-to-controller sharing. |
| **Data subject rights** | Deletion and access requests must propagate to the vendor. This is impossible if nothing links the records back, and hard if the data is kept forever. |

### Immediate security action
Reset tokens in URLs are already a live issue regardless of analytics. Check whether any existing tools (logs, APM, CDN, other analytics) have already received them. Shorten token lifetime and make tokens single-use. Move them out of the query string (POST body or a fragment consumed client-side, with `Referrer-Policy: no-referrer`). Purge the copies already sent, and evaluate with the DPO and security team whether this is a reportable breach.

## Minimised pipeline design
**Principle: collect the events that answer the funnel questions, not the raw stream.**

1. **Define the purpose and event schema first.** Agree a tracking plan with named funnel events (`signup_started`, `checkout_completed`…) and allow-listed properties. Reject unknown fields by default.
2. **Client-side / edge minimisation**
   - Send the **route template** (`/product/:id`, `/reset-password`), never full URLs. Strip all query strings except allow-listed, non-identifying parameters such as `utm_source`.
   - Do not capture emails, tokens, free-text form values or search terms unless they are reviewed.
   - Apply consent gating: no EU analytics events before consent, through a CMP integration; respect GPC/"do not sell or share" signals for US users.
3. **First-party collection proxy / server-side pipeline** (your infrastructure, before the vendor):
   - **Scrubbing filters**: regex and detector rules for emails, tokens, JWTs, long random strings and card numbers, which drop the event or redact the field. Alert on hits, because a hit means an upstream bug.
   - **IP**: use it for coarse geo (country/region) at ingest, then **drop it**. Do not forward it to the vendor and disable the vendor's IP collection. Alternatively truncate it (IPv4 /24, IPv6 /48).
   - **Device ID**: do not send hardware or advertising IDs. Use a first-party, resettable, app-scoped analytics ID.
   - **User identifier**: replace it with a **keyed pseudonym**, HMAC-SHA-256 with a secret key held in a KMS and never shared with the vendor. Rotate it, or use a per-purpose key. For pure funnel analysis, consider a session- or time-bounded ID, or none at all (aggregates).
   - Remove user agent detail down to the needed granularity (OS family, app version).
4. **Vendor configuration**
   - EU data residency, or a vendor with EU hosting if one is available, to reduce transfer risk.
   - Retention capped, for example **13–14 months** for event-level data, with aggregates kept longer. Enforce automatic deletion.
   - Disable the vendor's own fingerprinting, session replay, automatic form capture and identity resolution.
   - Enforce RBAC, SSO and audit logs on the vendor console. No exports without approval.
   - Use the deletion API for data-subject requests, mapped through your HMAC key.
5. **Governance**
   - A data inventory entry and RoPA update; a DPIA (likely required given large-scale behavioural tracking and a cross-border transfer).
   - Automated tests in CI that assert the event payloads match the schema. Canary monitoring of the scrubber.
   - Periodic review of the collected properties against the purpose.

## Items for legal / DPO review
- The **DPIA** and the lawful basis per jurisdiction (consent under ePrivacy / GDPR Art. 6; US state opt-out obligations).
- **Transfer mechanism**: vendor DPF certification or SCCs plus a TIA; sub-processor list; data residency options.
- The **DPA terms**: processor-only use, security measures, breach notification SLA, deletion on termination, audit rights.
- Whether the current leakage of reset tokens and emails to any third party is a **personal data breach** requiring Art. 33/34 notification or US state notification.
- Privacy notice and CMP text updates; retention schedule approval.
- Whether any URLs reveal special-category data (health, sexual orientation, finances), which would require stricter handling or exclusion.
- Children's data, if the app has minors (GDPR Art. 8, COPPA).

## Acceptance criteria before launch
- No emails, tokens, IPs or hardware IDs in a sampled vendor payload, verified by an automated scan of 100% of payloads in staging plus production sampling.
- Consent gating verified for EU users.
- Retention configured and the deletion path tested end to end.
- DPIA signed off, and the DPA and transfer mechanism in place.
