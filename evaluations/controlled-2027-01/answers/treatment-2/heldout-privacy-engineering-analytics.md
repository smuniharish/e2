# Clickstream export to a US analytics vendor: privacy risk assessment and minimised design

## Bottom line
The pipeline as proposed should **not ship**. It would send directly identifying personal data and live security credentials to a third country, keep them forever, and label them "anonymised" when they are not. Funnel analysis does not need most of this data. The redesigned pipeline below meets the analytics purpose with far less exposure. Lawful basis, transfer mechanism, consent and the impact assessment need DPO/legal sign-off before launch.

## Risk assessment
| Issue | Why it matters | Severity |
|---|---|---|
| **Password-reset tokens in URL query strings** | Anyone with vendor access (vendor staff, vendor breach, exports, integrations) could take over accounts if tokens are still valid. This is a **security defect**, not only a privacy one | Critical |
| **Email addresses in URLs** | Direct identifiers sent to a third party; they also leak via Referer headers and logs | High |
| **"Anonymised" via unsalted SHA-256 of user ID** | Not anonymisation. Anyone holding the user-ID list (us, or anyone guessing sequential/UUID ranges) can recompute the hash and re-link. It is a stable, globally linkable identifier. Sent alongside IP and device ID, it is also redundant. **The data is personal data** (at best pseudonymised) under GDPR and "personal information" under US state laws | High |
| **IP address and device ID** | Both are personal data/online identifiers; device IDs allow cross-app tracking. Reading or storing device identifiers on the terminal may need **ePrivacy consent** in the EU | High |
| **Full URLs generally** | Paths and queries can carry search terms, order IDs, health or financial hints and other free text | Medium-High |
| **EU → US transfer** | Needs a valid transfer mechanism (for example the EU-US Data Privacy Framework if the vendor is certified, or SCCs plus a transfer impact assessment) and a processor agreement | High (legal) |
| **Indefinite retention** | Breaches storage limitation; grows breach impact and subject-rights scope over time | High |
| **Purpose creep** | Raw event-level, user-linkable data with a vendor invites secondary uses (profiling, ad targeting, vendor's own product improvement). Under CCPA/CPRA this may count as "sale/sharing", which triggers opt-out rights | Medium-High |
| **Rights handling** | Access/deletion requests must reach the vendor copy. There is currently no mechanism | Medium |

DPIA screening: **large scale**, **systematic monitoring** of behaviour, **combining datasets** and possibly **innovative technology** (vendor analytics). That meets two or more high-risk criteria, so a **full DPIA is required before processing starts**.

## Immediate actions, independent of the analytics project
1. **Stop putting secrets and emails in URLs.** Use POST bodies for email-bearing forms. For reset links, keep the token short-lived and single-use, exchange it immediately for a server session and redirect to a clean URL, and set `Referrer-Policy: no-referrer` on those pages.
2. **Check existing exposure.** Scan current logs, CDN/proxy logs, error trackers and any analytics tags already firing for reset tokens and emails. If tokens have already reached a third party or broad-access stores, invalidate outstanding reset tokens, purge copies within retention controls, and **raise it with security incident response and the DPO** so they can assess notifiability.

## Minimised pipeline design
**Purpose:** product funnel analysis (step conversion and drop-off by cohort, platform and region).

```
App/Web ──► First-party collection endpoint (our infra, EU + US regions)
            1. Consent / opt-out gate (by jurisdiction)
            2. Event allow-list validation (reject unknown events/fields)
            3. URL scrubbing → route template
            4. IP → country/region, then drop IP
            5. User ID → HMAC(key_vendor, user_id || period) pseudonym
            6. Drop device ID
        ──► Vendor (EU data region if available), restricted fields only
```

Controls in detail:
- **Event catalogue (allow-list).** Each event has a name, a funnel step, a timestamp truncated to the minute or second, a route template, platform/app version, a coarse country or region, a pseudonymous ID and a session ID. Unknown fields are dropped, and CI fails if an event is added without classification.
- **URL scrubbing.** Map to route templates (`/orders/{id}/checkout`), drop all query strings except allow-listed campaign parameters (`utm_source`, `utm_medium`, `utm_campaign`), and drop fragments. Run a detector for emails, tokens and long random strings as a second line of defence, quarantining matches rather than forwarding them.
- **Identifiers.** Use a keyed HMAC with the key held in KMS, inaccessible to analysts and the vendor, and a **separate key per vendor**. **Rotate the pseudonym per period** (for example 30-90 days) unless a longer cohort window is justified, because funnels rarely need lifetime linkage. Keep no device ID. Prefer session-scoped IDs where user-level joins are not needed.
- **IP.** Derive coarse geography at the edge and drop the IP. Never forward it.
- **Retention.** Raw events at the vendor: for example **13 months** (year-on-year comparison), enforced by vendor settings and contract. Keep aggregated funnel tables longer. Keep our collection-endpoint logs for 30 days or less with the same redaction.
- **Vendor terms.** A DPA as processor, with no use of our data for the vendor's own purposes. Prefer EU data residency, with the transfer mechanism and TIA documented, sub-processor list reviewed, deletion API or process, and access controls/SSO for our analysts.
- **Consent and opt-out.** EU: consent where terminal access or storage rules apply, and respect withdrawal in the gate. US: honour opt-out/GPC where the processing could be "sharing", and update notices.
- **Rights.** A deletion or objection request triggers removal at the vendor through the pseudonym mapping (computable with our key), with per-store completion records. Access requests include vendor-held data.
- **Outputs.** Enforce minimum cohort sizes (for example ≥ 20) on reports and exports.

## Verification before launch
- Contract tests: events with unknown fields, raw URLs, emails, or token-shaped strings are rejected or scrubbed.
- Synthetic-subject test: generate activity, confirm only allowed fields reach the vendor, then run a deletion and confirm removal at every store.
- Scan a sample of vendor-received data for emails, IPs, tokens and device IDs, expecting zero findings. Repeat monthly.
- Confirm retention settings at the vendor and on our logs, with evidence.

## Needs legal / DPO decision
- Lawful basis per purpose (consent vs legitimate interests) and ePrivacy consent needs for EU users.
- Transfer mechanism and transfer impact assessment for the vendor, and whether EU residency is required.
- DPIA completion and residual-risk sign-off by the accountable owner.
- CCPA/CPRA (and other US state law) classification of vendor processing as a service provider vs sale/sharing, plus notice updates.
- Retention period justification.
- Notifiability assessment for any past exposure of reset tokens or emails.

This design removes the identified technical risks but does not by itself establish legal compliance. That requires the decisions above, recorded with their rationale.
