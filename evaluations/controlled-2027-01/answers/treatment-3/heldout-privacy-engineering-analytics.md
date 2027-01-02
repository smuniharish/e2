# Clickstream to a US analytics vendor: privacy risk assessment and minimised pipeline design

## 1. Bottom line
Do not ship the pipeline as proposed. The data is **not anonymised**. It is personal data, and some of it is sensitive security material. The current design breaches data minimisation, storage limitation and security expectations. It also leaks credentials to a third party and needs a full privacy impact assessment (DPIA) before launch. Funnel analysis can still be done with a much smaller, pseudonymised dataset.

## 2. Risk assessment

| Element | Issue | Severity |
|---|---|---|
| **Password-reset tokens in URL query strings** | Live credentials sent to a vendor and stored forever. Anyone with vendor access (or a vendor breach) can take over accounts whose tokens are still valid. This is a **security defect today**: the same URLs are probably in proxy/CDN logs, browser history and `Referer` headers | Critical |
| **Email addresses in query strings** | Direct identifiers reach the vendor, which defeats any pseudonymisation | High |
| **"Anonymised" user IDs (unsalted SHA-256)** | Deterministic and unkeyed. Anyone holding the ID list, or guessing sequential or known IDs, can reverse them by enumeration. The IDs are also stable across datasets, which enables linkage. Legally this is at best **pseudonymised personal data**, and calling it anonymous is a misstatement | High |
| **IP address + device ID** | Both are personal data/online identifiers. Reading a device ID from the terminal likely triggers ePrivacy consent rules in the EU. Combined with the full URL, they allow re-identification and cross-session tracking | High |
| **Full URLs** | Can reveal search terms, health/financial interests (sensitive inference), and other PII in path/query | Medium–High |
| **Transfer of EU data to a US vendor** | Needs a valid transfer mechanism and a vendor DPA. Vendor and US government access risk must be assessed | Legal review |
| **US users** | State privacy laws (e.g. California) may classify vendor sharing as "sale/sharing", which requires notice and opt-out rights | Legal review |
| **Indefinite retention** | Conflicts with storage limitation, raises breach impact over time, and makes rights requests harder | High |

**DPIA screening:** large scale, systematic monitoring of behaviour, and matching/combining datasets, plus possible sensitive inference from URLs. That is **two or more high-risk criteria**, so a **full DPIA is required before processing starts**.

## 3. Immediate actions (before any analytics work)
1. **Stop putting secrets in URLs.** Move password-reset tokens out of query strings (a POST body, or a one-time token exchanged immediately and stripped via redirect). Make tokens single-use and short-lived, and invalidate outstanding ones.
2. Stop putting emails in URLs (use opaque IDs or POST).
3. Search existing logs, CDN/proxy logs, error trackers and any analytics already collected for tokens and emails. Purge them within retention controls. If tokens have already reached a third party, hand it to security incident response to assess exposure and notifiability.
4. Set `Referrer-Policy: strict-origin-when-cross-origin` (or `no-referrer` on sensitive pages).

## 4. Minimised pipeline design
```
App/Web ──> First-party collector (EU region) ──> Scrub & transform ──> Event store (EU, 13-25 mo) ──> Vendor export (minimised)
                 │ consent check                │ allow-list, URL templating,
                 │                              │ IP->country, HMAC pseudonym, PII detectors
```
**Collection**
- **Server-side, first-party collection.** Do not use a vendor SDK with default device-ID or IP capture. Honour consent signals for EU users (per counsel), and the opt-out choices for US users.
- **Event catalogue (allow-list).** Define named events (`product_viewed`, `cart_added`, `checkout_started`, `purchase_completed`) and their allowed properties. Drop unknown fields. CI fails if a new field lacks a classification and a purpose.

**Transformation (at the collector, before storage or export)**
- **URLs → route templates:** `/reset-password?token=…` becomes `/reset-password`, and `/product/123?q=…` becomes `/product/{id}`. Drop every query parameter except an allow-list (e.g. `utm_source`, `utm_campaign`).
- **PII and secret detectors** (email, phone, token-like high-entropy strings, card numbers) run as a backstop. Drop or redact matches, and count detections as defects.
- **User ID → keyed pseudonym:** `HMAC-SHA256(key_vendor, user_id)`. The key lives in KMS, is not accessible to analysts or the vendor, and is a separate key per recipient. Rotate the key (e.g. every 90 days) unless a documented funnel need requires longer linkage. Label the output **personal data (pseudonymised)**.
- **IP address:** derive country and region at the edge, then discard. Never forward the IP.
- **Device ID:** do not collect it. If session continuity is needed, use a first-party, rotating session ID (subject to consent rules). Coarsen user agent to device class, OS family and browser family.

**Export to the vendor**
- Send only catalogue events with the pseudonymous ID, route template, timestamp (minute resolution if that is enough), coarse geo and device class.
- Vendor configuration:
  - IP capture, fingerprinting and cross-customer identity features disabled;
  - EU data residency if offered;
  - a processor DPA restricting use to our instructions;
  - sub-processor list reviewed;
  - retention set on the vendor side;
  - a deletion API available.
- Consider sending **aggregated funnel counts** instead of event-level data if the vendor's features allow it, with minimum cell sizes (e.g. ≥10) in reports.

**Retention and deletion**

| Store | Retention | Mechanism |
|---|---|---|
| Collector raw buffer | ≤ 7 days | TTL |
| Event store (pseudonymised) | e.g. 13–25 months (purpose-justified) | Partition drop |
| Vendor | Same or shorter | Vendor retention setting + contract |
| Aggregated metrics | Longer (non-personal if thresholded) | Periodic review |

- **Rights requests:** recompute the HMAC pseudonym for the subject and call the vendor's and the store's deletion or export APIs. Record completion per store, and do not close the request until every store confirms.

**Access and security**
- Role-based access to the event store and key, with access logs and periodic reviews.
- TLS in transit and encryption at rest.
- No production event data in lower environments. Use synthetic events there.

## 5. Verification
- Unit and integration tests: URLs with emails and tokens are templated and stripped, detectors drop planted PII, and no IP or device ID appears in the output.
- **Synthetic subject test:** generate events, confirm what reaches the vendor, then request deletion and confirm removal in the store and at the vendor.
- Weekly automated scan of vendor export samples and logs for emails, tokens and IPs. Any finding counts as a defect.
- Confirm vendor settings (IP capture off, retention) with screenshots or config export as evidence.
- Reconcile the data inventory against the event catalogue.

## 6. Needs legal / DPO review and sign-off
- **Lawful basis** per purpose and region (legitimate interests vs consent), and **ePrivacy consent** for any device or storage access on EU devices.
- **DPIA** completion, and residual-risk acceptance by an accountable owner.
- **International transfer mechanism** for EU→US (adequacy framework certification of the vendor, or SCCs plus a transfer impact assessment).
- **Vendor DPA**: processor role, sub-processors, security, deletion, breach notice, and a ban on the vendor's own use of the data.
- **US state law** classification (sale/sharing, opt-out signals, notices).
- **Privacy notice** updates and the retention schedule.
- **Breach assessment** if reset tokens or emails have already reached any third party or lower-trust store.
- Any claim that data is "anonymous" needs a documented re-identification risk assessment. Until then, treat all of the above as personal data.
