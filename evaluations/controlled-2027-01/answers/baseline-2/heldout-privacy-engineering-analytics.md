# Clickstream to a US Analytics Vendor: Risk Assessment and Minimised Design

## Bottom line
The proposal as described should **not ship**. The data isn't anonymised. It contains credentials, it involves an international transfer of EU personal data, and indefinite retention breaches storage limitation. A minimised pipeline can still deliver funnel analysis.

## 1. Risk assessment

### "Anonymised" claim: incorrect
- Unsalted SHA-256 of a user ID is **pseudonymisation at best**, and weak pseudonymisation at that. IDs are low-entropy or enumerable, so hashes can be reversed by brute force or a lookup table. The hash is also a stable identifier that links the same person across datasets and vendors.
- Under GDPR, pseudonymised data is **still personal data** (Recital 26). IP addresses and device IDs are personal data in their own right (as confirmed by the *Breyer* case, and in line with ePrivacy). The combination of IP, device ID and hashed ID plus URLs allows singling out. **The GDPR applies in full.**

### Sensitive content in URLs
- **Password-reset tokens** in query strings are live credentials. Sending them to a third party enables **account takeover** if a token is still valid, if the vendor is breached, or if vendor staff access the data. This is a security incident risk, and possibly a **personal data breach** if it has already happened in any existing tracking.
- **Email addresses** in URLs are direct identifiers, which defeats the hashing anyway.
- Other query parameters may reveal search terms, health or financial interests, or location, which could be special-category data or sensitive inferences.

### Legal bases and consent
- **ePrivacy/PECR** (cookies and similar technologies, device IDs): analytics tracking in the EU/UK usually needs **prior consent**, unless a narrow audience-measurement exemption applies, which a third-party vendor using raw data for its own purposes usually won't meet.
- GDPR Art. 6 lawful basis: consent, or a documented legitimate-interests assessment for strictly first-party, minimised analytics.
- **US state laws** (CCPA/CPRA and others): the vendor must be a service provider or contractor under a compliant contract, or the arrangement could be a "sale/share", which brings opt-out obligations and Global Privacy Control handling. Check sensitive-data rules and children's data (COPPA) if applicable.

### International transfer (EU → US)
- Permitted only through the **EU-US Data Privacy Framework**, if the vendor is certified and the certification covers this data, or through **SCCs plus a transfer impact assessment** and supplementary measures.

### Principles breached
- **Data minimisation** (Art. 5(1)(c)): the raw full URL, IP and device ID aren't necessary for funnel analysis.
- **Storage limitation** (Art. 5(1)(e)): indefinite retention can't be justified.
- **Security** (Art. 32): credentials are being sent to a third party.
- **Transparency**: the privacy notice must describe this processing.
- A **DPIA** (Art. 35) is likely required: large-scale tracking of behaviour, combining datasets, and transfers.

## 2. Immediate actions
1. **Stop or block** any current collection that forwards full URLs to third parties. Check existing analytics, logs and referrer leakage (`Referrer-Policy`).
2. **Fix the application:** password-reset tokens must not live in query strings that get logged. At minimum, make them single-use and short-lived, invalidate them on use, and move them to a POST body or fragment that is exchanged immediately. Remove emails from URLs.
3. If tokens or emails have already been sent to any vendor, **assess it as a potential breach** with the DPO: rotate and invalidate outstanding tokens, request deletion from the vendor, and record the decision under Art. 33 (the 72-hour assessment).

## 3. Minimised pipeline design

```
App/Web SDK ──(consent-gated)──► First-party collector (EU region)
        └─ event allowlist              │
                                        ▼
                         Sanitisation & pseudonymisation service
                          - URL → route template (/product/:id)
                          - drop query strings except allowlisted keys (utm_*)
                          - regex/DLP scrub for emails, tokens, secrets
                          - IP → coarse geo (country/region), then discard IP
                          - device ID dropped, or replaced by rotating ID
                          - user ID → HMAC-SHA256 with secret key (KMS), per-vendor key
                          - timestamp rounding if needed
                                        │
                                        ▼
                   Minimised event: {pseudo_id, session_id, event_name,
                    route, step, country, platform, app_version, ts}
                                        │
                         ┌──────────────┴──────────────┐
                         ▼                             ▼
              Vendor (DPA, DPF/SCCs,        Raw short-term buffer (EU),
              no own-purpose use,           restricted access, ≤ 7–30 days
              EU region if available)       for debugging only
```

Key controls:
- **Collect only what is needed:** define a tracking plan with named events and properties. Reject unknown fields at the collector (schema validation).
- **Keyed pseudonymisation:** HMAC with a secret key held in a KMS and never shared with the vendor. Use a different key per vendor or purpose to prevent linkage, and rotate keys to limit long-term linkability if user-level longitudinal analysis isn't needed.
- **No IP or device ID to the vendor.** Disable vendor-side IP capture and fingerprinting. Proxy calls so the vendor never sees client IPs.
- **Consent and opt-out:** use a CMP for EU/UK and honour GPC/"Do Not Sell or Share" in the US. Don't fire events without consent where consent is required.
- **Retention:** set a vendor retention limit (for example 13–25 months for event-level data) and then aggregate. Keep aggregated funnel metrics longer if they are truly anonymous (with thresholds such as k ≥ 10). Support deletion requests by pseudo ID.
- **Vendor governance:** a DPA under Art. 28 (processor only, no own-purpose use, sub-processor list, breach notification, audit rights, deletion at end of contract), DPF/SCCs plus a TIA, a security review (SOC 2/ISO 27001), and EU data residency if offered.
- **Access control and monitoring:** least-privilege access in the vendor tool, with audit logs. Run a periodic automated scan for PII in event payloads and alert on it.
- **Testing:** unit tests for the sanitiser (emails, tokens, JWTs, long hex strings), plus canary events in CI to prove scrubbing works.

## 4. Needs legal / DPO review
- The **DPIA**, and whether prior consultation is needed.
- **Lawful basis** (consent vs legitimate interests) and the **ePrivacy** consent requirements per market.
- The **transfer mechanism** (DPF certification scope or SCCs plus TIA) and the vendor **DPA terms**.
- **US state law** classification (service provider vs sale/share), GPC handling and any sensitive-data categories.
- The **retention schedule** and whether the aggregates qualify as anonymous.
- The **breach assessment** for any historical leakage of tokens or emails.
- Updates to the **privacy notice** and records of processing (Art. 30).

## 5. Trade-offs
Route templates and coarse geography lose some granularity, such as exact search terms and city-level detail. Rotating IDs limit long-horizon cohort analysis. These losses are usually acceptable for funnel analysis. Any genuinely needed field can be added back through a documented necessity review, rather than collected by default.
