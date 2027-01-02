# Clickstream export to a US analytics vendor: privacy and security assessment and a minimised design

## 1. Summary
The plan as proposed should **not ship**. It would send direct and indirect identifiers, credentials (password-reset tokens) and email addresses for EU and US consumers to a third-party vendor in another jurisdiction, and keep them forever. Calling the data "anonymised" is wrong: an unsalted SHA-256 hash of a user ID is **pseudonymous personal data at best**. Anyone who knows or can enumerate the ID space can reverse it, and the IP address and device ID identify people anyway. The funnel analysis goal can be met with a much smaller, pseudonymised, aggregated dataset, described below.

## 2. Risks identified

| # | Risk | Why it matters |
|---|---|---|
| 1 | **Password-reset tokens in URLs** sent to the vendor | A live credential. Anyone with vendor access, or anyone who breaches the vendor, could take over accounts. This is a **security defect and possibly an existing incident** if tokens already flow to logs, referrers or third parties. |
| 2 | **Email addresses in query strings** | Direct identifiers. They make any hashing pointless and can be matched to other data. |
| 3 | **Unsalted SHA-256 of user ID labelled "anonymised"** | Deterministic and reversible by enumeration or lookup. It links records across time and across datasets. Under GDPR this is still personal data, so all obligations apply. |
| 4 | **Full IP addresses and device IDs** | Online identifiers. They allow linkage, location inference and fingerprinting. Device IDs may need consent under ePrivacy/PECR-type rules, and similar consent rules may apply in US states. |
| 5 | **Raw event-level clickstream** | Detailed behavioural profiles. Full URLs may also reveal sensitive interests (health, finance, search terms). |
| 6 | **Indefinite retention** | Breaches the storage-limitation principle, grows the impact of any breach, and makes deletion requests impossible to honour. |
| 7 | **Transfer from the EU to the US** | Needs a valid transfer mechanism (for example the vendor's EU-US Data Privacy Framework certification, or SCCs plus a transfer impact assessment). This is for counsel to decide. |
| 8 | **Vendor role and secondary use** | The vendor must act as a processor under a DPA. Check whether it uses the data for its own purposes (model training, benchmarking), which would make it a controller and require additional disclosures. For US states (for example CCPA/CPRA), sharing for cross-context behavioural advertising is treated as "sale/sharing" and gives users opt-out rights. |
| 9 | **Rights requests** | There is no way to find or delete a subject's events at the vendor. |

**Impact assessment screening.** The plan meets several high-risk criteria: large scale, systematic monitoring of behaviour, matching or combining datasets, and possibly sensitive data inferred from URLs. A **full DPIA is required before processing starts**.

## 3. Immediate actions (before any design work)
1. **Stop putting secrets in URLs.** Move password-reset tokens into a POST body, or into a URL fragment that the app exchanges straight away for a short-lived, single-use token. Stop putting emails in query strings.
2. **Check whether tokens and emails have already leaked** to existing logs, CDN/proxy logs, APM tools, error trackers, `Referer` headers or current analytics SDKs. If they have, purge the copies, **invalidate the outstanding reset tokens**, and hand over to security incident response and the DPO, who will assess whether it must be notified.
3. Set `Referrer-Policy: strict-origin-when-cross-origin` (or `no-referrer`) on sensitive pages.

## 4. Minimised analytics pipeline design

**Collection (server-side, allow-list):**
- Define an **event catalogue** for the funnel: `event_name`, `funnel_step`, `route_template` (for example `/product/{id}`, never the raw URL), `timestamp` (truncated to the minute), `platform`, a coarse `country`/`region`, `app_version`, and an experiment variant.
- Nothing outside the catalogue is sent. **Drop query strings entirely**, and keep only allow-listed parameters such as `utm_source`, checked against patterns. Anything that matches an email, token or long random string is rejected, and a detector alert fires.
- Do **not** send IP addresses. Derive coarse geography in your own infrastructure at ingest, then discard the IP (or truncate it, for example to /24 for IPv4 and /48 for IPv6, if geo is needed).
- Do **not** send device IDs or advertising IDs. Collect from the server side rather than through a vendor SDK with default data capture, or configure the SDK to disable automatic collection.

**Pseudonymisation:**
- Replace the user ID with an **HMAC-SHA-256 using a secret key held in a KMS**. Analysts and the vendor have no access to the key. Use a key per purpose, and **rotate the pseudonym per period** (for example every 90 days) unless a longer cohort window is justified.
- This data is still **personal data**. Label it as such in the inventory, contracts and notices.
- Keep a restricted mapping only if it is genuinely needed for rights requests. Otherwise handle deletion by pseudonym, computing the HMAC on request.

**Consent and notice:**
- Gate collection on consent where ePrivacy/PECR-type rules require it for non-essential device access. Honour Global Privacy Control and opt-out signals for US states. Update privacy notices.

**Vendor:**
- DPA with processor terms: no secondary use, sub-processor list, security measures, breach notification, deletion API or process, and an EU data region if available.
- A transfer mechanism and a transfer impact assessment, as decided by counsel.
- Security review of the vendor (SOC 2/ISO 27001 evidence, access controls).

**Retention and deletion:**
- Raw events at the vendor: **13 months** (long enough for year-on-year funnels), enforced by the vendor's retention setting.
- Aggregated funnel tables (with a minimum cell size of, for example, 10 users or more): longer retention, reviewed annually.
- Internal raw logs: 30 days or less.
- Deletion propagation: a `subject.deleted` event triggers the vendor's deletion API, completion is recorded per store, and the request is reconciled before it is closed.

**Reporting:**
- Funnels run on pseudonymous, allow-listed events only. Suppress small groups in dashboards and exports.

## 5. Verification
- **Automated tests in CI:** events that contain emails, tokens, IPs or device IDs are rejected. Route templates replace raw URLs. Unknown fields are dropped because an allow-list is used, not a deny-list.
- **Detector scans** of samples in the vendor export and pipeline logs (regex and entropy checks for emails, tokens and IPs). Target zero findings, and treat any finding as a defect.
- **End-to-end test with a synthetic subject:** generate events, export them, then request deletion and confirm they are removed at the vendor and in internal stores within the deadline.
- Confirm the HMAC key is not accessible to analysts or the vendor, with access reviewed.
- Confirm retention settings are actually enforced (check the age of the oldest record).

## 6. Needs legal/DPO review and sign-off
- The lawful basis for each purpose (legitimate interests with a balancing test, or consent), and consent requirements under ePrivacy/PECR for device access.
- **DPIA** sign-off and acceptance of residual risk by the accountable owner.
- The EU-to-US transfer mechanism and transfer impact assessment, and the vendor's controller/processor status and DPA.
- US state law: whether sharing with the vendor counts as "sale/sharing"; opt-out and GPC handling; notice updates.
- The retention periods.
- **Incident assessment and notification**, if reset tokens or emails have already been exposed to third parties or logs.
- Any claim of "anonymisation" in documentation or contracts. It must not be made for this dataset.
