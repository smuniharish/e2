# UTM taxonomy and consent

Conventions, validation code and record designs for trustworthy campaign data and consent evidence. The Python validator was executed; outputs shown are from that run.

## 1. Campaign tagging parameters

| Parameter | Purpose | Rule | Example |
|---|---|---|---|
| `utm_source` | Who sent the traffic (site, publisher, newsletter, platform) | Required; lowercase, hyphenated token | `newsletter`, `partner-acme` |
| `utm_medium` | Channel type | Required; value from the controlled list below | `email` |
| `utm_campaign` | The initiative | Required; must match the campaign naming pattern | `2026-q4_emea_onboarding_sizing-guide` |
| `utm_id` | Campaign identifier used to join cost or other imported data | Recommended when cost data is imported | `c-20261104-017` |
| `utm_term` | Paid search keyword or audience | Optional; usually auto-filled by the ad platform | `heat-pump-sizing` |
| `utm_content` | Creative or link variant | Optional; short descriptive token | `hero-button`, `video-15s` |
| `utm_source_platform`, `utm_creative_format`, `utm_marketing_tactic` | Buying platform, creative format, tactic | Optional; some analytics tools collect but do not report every one | `dv360`, `video`, `prospecting` |

Freshness: supported parameters and reporting behaviour change with analytics releases; last reviewed 2026-12.

Rules:
- Values are case-sensitive in analytics, so always lowercase.
- Use hyphens inside a token and underscores only as separators in the campaign pattern.
- No personal data (emails, names, customer IDs) in any URL parameter.
- Do not add campaign parameters to internal links between your own pages; use events or internal parameters instead.
- Where the ad platform supports automatic tagging, decide one method per platform and document it, so manual tags do not conflict.

## 2. Controlled medium values (example list)

| Value | Use for |
|---|---|
| `cpc` | Paid search clicks |
| `paid-social` | Paid placements on social platforms |
| `display` | Banner and native display |
| `video` | Paid video |
| `email` | Owned email sends |
| `organic-social` | Unpaid posts on owned social accounts |
| `affiliate` | Commission-based partners |
| `referral` | Manually tagged links on partner or press sites |
| `partner` | Co-marketing with partners |
| `sms` | Text messages |
| `qr` | QR codes on physical material |
| `print` | Short URLs printed in physical media |

Align these values with the channel grouping rules of the analytics tool so traffic lands in the intended default channel; check the tool's current channel definitions before changing the list.

## 3. Validator

```python
import re
from urllib.parse import urlsplit, parse_qs

ALLOWED_MEDIUM = {"cpc", "paid-social", "display", "video", "email", "organic-social",
                  "affiliate", "referral", "partner", "sms", "qr", "print"}
TOKEN = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
CAMPAIGN = re.compile(r"^\d{4}-q[1-4]_[a-z]{2,4}_[a-z0-9-]+_[a-z0-9-]+$")
REQUIRED = ("utm_source", "utm_medium", "utm_campaign")

def utm_problems(url):
    q = parse_qs(urlsplit(url).query, keep_blank_values=True)
    problems = []
    for key in REQUIRED:
        if not q.get(key) or not q[key][0]:
            problems.append(f"missing {key}")
    for key, values in q.items():
        if key.startswith("utm_") and len(values) > 1:
            problems.append(f"duplicate {key}")
    src = q.get("utm_source", [""])[0]
    med = q.get("utm_medium", [""])[0]
    camp = q.get("utm_campaign", [""])[0]
    if src and not TOKEN.match(src):
        problems.append(f"utm_source not lowercase-hyphen: {src}")
    if med and med not in ALLOWED_MEDIUM:
        problems.append(f"utm_medium not in controlled list: {med}")
    if camp and not CAMPAIGN.match(camp):
        problems.append(f"utm_campaign does not match pattern: {camp}")
    return problems

ok = ("https://example.com/guide?utm_source=newsletter&utm_medium=email"
      "&utm_campaign=2026-q4_emea_onboarding_sizing-guide")
bad = "https://example.com/guide?utm_source=Newsletter&utm_medium=E-mail&utm_campaign=Q4 promo"
print(utm_problems(ok))   # []
print(utm_problems(bad))
# ['utm_source not lowercase-hyphen: Newsletter', 'utm_medium not in controlled list: E-mail',
#  'utm_campaign does not match pattern: Q4 promo']
```

Use it in the link builder (block generation of bad links), in pre-launch QA (scan all destination URLs exported from ad platforms and email tools), and as a weekly audit of landing-page sessions with non-conforming values.

## 4. Data dictionary template

| Field or metric | Definition | Type and allowed values | Calculation | Source of truth | Owner | Known gaps |
|---|---|---|---|---|---|---|
| `lifecycle_stage` | Current funnel stage of a person | Picklist: subscriber, lead, mql, sal, sql, customer, disqualified | Set by scoring and sales workflow | CRM | Marketing ops | Historic records before migration lack timestamps |
| MQL count | People entering MQL in the period | Integer | Count of `mql_date` within period, deduplicated by person | CRM | Marketing ops | Recycled leads excluded |
| Sourced pipeline | Value of opportunities whose original source is a marketing programme | Currency | Sum of amount at creation where `original_source` in marketing list | CRM | Revenue ops | Depends on correct original-source capture |
| Email click rate | Unique clickers / delivered | Ratio | Unique human clicks / delivered, excluding bot-detected clicks | Email platform | Lifecycle marketing | Security scanners may click links |

## 5. Consent and preference record

Store consent as an append-only event history, separate from the contact profile.

| Field | Example | Note |
|---|---|---|
| `subject_id` | internal person id | Not the email address alone; survives email changes |
| `purpose` | `marketing-email`, `ads-personalisation`, `analytics` | One record per purpose |
| `status` | `granted`, `withdrawn`, `objected` | Event-level status |
| `timestamp` | 2026-11-04T10:15:00Z | UTC |
| `channel_and_source` | `web-form:/newsletter`, `event-badge-scan` | Where it was captured |
| `notice_version` | `privacy-notice-v7` | The text the person saw |
| `wording_shown` | exact checkbox or prompt text | Evidence of what was agreed |
| `method` | `unticked-checkbox`, `double-opt-in-confirmed` | How it was given |
| `jurisdiction_basis` | recorded by privacy team | Legal basis and rules are jurisdiction-specific; confirm locally |
| `captured_by` | system or user id | Accountability |

Propagation rules:
- Current status per purpose is derived from the latest event and synced to every sending, advertising and analytics system.
- Withdrawals and objections propagate faster than grants; monitor sync lag.
- Suppression lists (unsubscribed, objected, hard-bounced, complaint, do-not-contact, legal hold) are applied at send time and before any audience upload.
- Retain consent evidence according to the retention schedule set by privacy or legal.

## 6. Campaign QA gates

| Gate | Pass criteria |
|---|---|
| Brief and approvals | Objective, audience, offer, budget approved; claims and legal review recorded where triggered |
| Audience | Built from consented records for the purpose; suppression applied; size sane versus expectation |
| Links | All destination URLs return success; validator passes; no personal data in URLs |
| Tracking | Conversion events and consent behaviour tested in staging and production |
| Content | Personalisation fallbacks tested; unsubscribe and preference links work; sender identity correct; accessibility checks done |
| Send or launch | Test send reviewed by a second person; schedule and time zone confirmed |
| Post-launch | Delivery, bounce, complaint and click anomalies checked within 24 hours |

## 7. Access and integration review (quarterly)

- List every user per tool with role; remove leavers and inactive accounts; downgrade excess admin rights.
- No shared logins; enforce single sign-on and multi-factor authentication where supported.
- Inventory API keys, connected apps and integration users; rotate or revoke unused ones; store secrets in a managed vault.
- Confirm vendor data-processing terms and sub-processor lists for tools handling personal data.
- Record evidence of the review in the obligation register.

## 8. Affiliate tracking operations

Affiliate programmes (see `partnerships-alliances`, [affiliate-programme-design.md](../../partnerships-alliances/references/affiliate-programme-design.md)) need tracking that finance can pay from:

- **Identifiers:** use the affiliate network's click id or a first-party affiliate id parameter, stored on the order with the click time; tag affiliate traffic with a controlled `utm_medium` value (for example `affiliate`) and the affiliate id as `utm_source` or a dedicated parameter, not free text.
- **Window and model in configuration:** configure the attribution window and deduplication rule (for example, no affiliate credit when a paid-search click came last) exactly as the terms state; record the configuration version with each change.
- **Codes:** keep a register of affiliate-specific discount codes with owner, start and end date, and whether code-only use earns commission.
- **Server-side confirmation:** send conversions with order id, value and currency from the order system, and send refunds and cancellations so commission is reversed before approval.
- **Reconciliation:** monthly, reconcile network-reported conversions and commission with the order system and refunds, within an agreed tolerance; investigate differences before approving payouts.
- **Consent:** affiliate tracking cookies and identifiers follow the same consent rules as other marketing tracking; document how declined consent affects attribution.
- **Test orders** after every tracking or checkout change, using the set in the affiliate programme reference.
