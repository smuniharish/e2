# Clickstream to a US analytics vendor: privacy and security assessment, and a minimised design

## Key findings

1. **The data is not anonymised.**
   - An unsalted SHA-256 hash of a user ID is **pseudonymised** personal data under GDPR (Recital 26 and Art. 4(5)). It can be reversed by enumerating or brute-forcing the user-ID space, and it is a stable identifier that lets events be linked and singled out.
   - IP addresses and device IDs are personal data in their own right.
   - So all of GDPR applies, along with ePrivacy (cookie and SDK consent), CCPA/CPRA and US state laws.
2. **Security-critical secrets in URLs.**
   - Password-reset tokens in query strings give **account takeover** to anyone with access to the vendor data, or to any breach of it, while the tokens remain valid.
   - Emails in URLs are direct identifiers.
   - This is an immediate security defect, independent of privacy law.
   - Tokens in URLs also leak through Referer headers, logs and browser history.
3. **Indefinite retention** breaches storage limitation (Art. 5(1)(e)) and increases breach impact.
4. **International transfer.**
   - EU data going to a US vendor needs a transfer mechanism: the EU-US Data Privacy Framework if the vendor is certified, otherwise SCCs plus a transfer impact assessment.
   - A DPA under Art. 28 is also needed.
5. **Purpose and lawful basis.**
   - Funnel analysis needs a defined purpose and legal basis.
   - Client-side tracking and device identifiers usually need **consent** under ePrivacy Art. 5(3).
   - US rules may require "sale/share" opt-outs depending on the vendor's role (service provider vs third party).
6. **Data minimisation** (Art. 5(1)(c)): full URLs, raw IPs and device IDs exceed what funnel analysis needs.

## Immediate actions (security)

- **Stop sending** full URLs with query strings until the stripping is in place.
- Remove reset tokens from URLs entirely. Use short-lived single-use tokens and POST-based or fragment-based flows. Also:
  - set `Referrer-Policy: no-referrer` on the reset pages
  - **invalidate outstanding reset tokens**
  - move email out of the URL
- Treat data already sent to any vendor as a potential incident. Assess what was exposed, whether tokens were still valid, and vendor access logs. Request deletion from the vendor. Assess the breach-notification obligations (GDPR Art. 33/34, a 72-hour clock once you are aware of a breach) with the DPO.

## Minimised pipeline design

```
App/Web SDK --(consent-gated)--> First-party collection endpoint (EU region for EU users)
   -> Sanitisation & pseudonymisation service
   -> Minimised event stream -> Vendor (or self-hosted analytics)
   -> Raw data: not retained (or ≤ 7 days, restricted, for debugging)
```

**Collection**
- Gate tracking on a consent management platform. Fire no analytics SDK before consent where consent is required. Honour opt-outs and Global Privacy Control signals for US users.
- Define an **event schema allow-list**: event name, timestamp (truncated to the minute or hour if that is enough), funnel step, a route **template** (`/product/:id`, not the full URL), coarse device class and OS, coarse geography (country or region). Drop any field that is not on the allow-list.

**Sanitisation, done server-side before any export**
- Parse URLs. Keep the path template and a **parameter allow-list**, for example `utm_*` campaign tags. Strip everything else.
- As defence in depth, run regex and detector checks for emails, tokens, phone numbers and JWTs. Drop or quarantine events that match, and alert.
- **IP:** use it only to derive the country or region at the edge, then discard it. Do not forward it.
- **Device ID:** do not send the advertising ID (IDFA/GAID). Use an app-scoped analytics ID instead, or none.
- **User identifier:** replace it with a **keyed HMAC** (HMAC-SHA-256 with a secret key held in a KMS, not shared with the vendor). Rotate the key or scope it per purpose, for example a rotating key per quarter, to limit long-term linkability. This is still pseudonymous data, not anonymous, but re-identification requires the key. For funnels, a session-scoped random ID may be enough.
- Consider aggregation or thresholds (k-anonymity, minimum cohort sizes) for reports, and removal of small cells.

**Vendor and storage**
- Prefer EU data residency at the vendor, or self-hosted analytics for EU users, to avoid or reduce transfers.
- Put in place a DPA (Art. 28) with processor-only use, no secondary use or model training, sub-processor controls, audit rights, deletion on termination, and breach notice. Use DPF or SCCs plus a TIA.
- **Retention:** raw events at most 30 days (or none), pseudonymous event data for 13–25 months, then aggregate-only. Enforce this with vendor TTL settings and test that deletion works.
- Support data-subject rights: deletion or opt-out by pseudonymous ID, which needs a mapping held internally.
- Access controls: least privilege, SSO and MFA for vendor console access, audit logs, encryption in transit and at rest.

**Governance**
- Record the processing in the RoPA.
- Carry out a **DPIA**, which is likely required given large-scale tracking, cross-border transfer and behavioural profiling.
- Update the privacy notice and cookie and SDK disclosures.
- Add automated tests in CI that fail if non-allow-listed fields or PII patterns appear in outbound payloads.
- Run periodic sampling audits of what the vendor actually receives.

## Needs legal or DPO review

- The lawful basis for each purpose (consent vs legitimate interests), and the ePrivacy consent requirements for the SDK and identifiers in each EU market.
- The vendor's role (processor or service provider vs independent controller or third party), the DPA terms, and the CCPA "sale/sharing" classification and opt-out obligations.
- The transfer mechanism: whether the vendor is DPF-certified, SCC module selection, and the TIA.
- The DPIA conclusion and residual risk sign-off.
- Retention periods.
- The **incident assessment** for tokens and emails already sent, and whether notification is needed.
- Whether any US state laws with sensitive-data or minors' rules apply (for example if the app serves teenagers or collects precise geolocation).
- The wording of the privacy notice.

## Trade-offs

- Route templates and coarse geography lose some analytic detail, but funnels rarely need full URLs.
- Rotating HMAC keys limits long-term cohort analysis; choose the rotation period according to the analysis horizon the business can justify.
- Consent gating reduces data coverage. Model the gap statistically rather than bypassing consent.
