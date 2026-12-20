# Worked example: multi-tenant invoicing service

This example shows a complete, compact threat model for a realistic service. Adapt the structure; do not copy the threats blindly, because they depend on this system's specific flows and assumptions.

## 1. Scope and objectives
- **System**: invoicing SaaS. Tenants (businesses) create invoices, customers pay via a hosted page, tenants download PDF invoices and configure payout bank details.
- **Revision**: design rev 3, service commit range up to the current main branch.
- **In scope**: web app, API gateway, invoice-service, pdf-renderer, payout-service, PostgreSQL, object storage for PDFs, background email worker, CI/CD pipeline deploying to the cluster.
- **Out of scope**: payment card processing (delegated to a payment provider via redirect; the card data never touches our systems), corporate IT.
- **Security objectives**:
  - O1 No tenant can read or modify another tenant's invoices, customers or payout details.
  - O2 Payout destination can only be changed by a tenant owner with recent strong authentication.
  - O3 Invoice totals and payment status cannot be forged by customers.
  - O4 Service remains available under abusive load from a single tenant or anonymous client.

## 2. Assets and actors
| Asset | Classification | Why it matters |
|---|---|---|
| Invoice records and PDFs | Confidential, may contain personal data | Disclosure across tenants is a breach |
| Payout bank details | Highly sensitive, financial | Redirection causes direct monetary loss |
| Session cookies, API tokens | Credential | Enables impersonation |
| Signing key for payment webhooks | Secret | Forged webhooks mark invoices paid |
| Deployment credentials | Secret, high privilege | Full compromise |

| Actor | Authentication | Privilege | Notes |
|---|---|---|---|
| Anonymous internet user | none | public pages, hosted payment page by link | can guess links |
| Customer (payer) | possession of invoice link token | view and pay one invoice | |
| Tenant member | password + optional MFA | read/write tenant invoices | |
| Tenant owner | password + MFA required | payout settings, user admin | |
| Payment provider | HMAC-signed webhook | marks invoices paid | external party |
| Support operator | SSO + MFA | read-only tenant view, impersonation with ticket | insider risk |
| CI pipeline identity | workload identity federation | deploys images | supply-chain risk |

## 3. Data flow diagram
```mermaid
flowchart LR
  B([Browser]) -->|F1 HTTPS session cookie| GW[API gateway]
  C([Payer]) -->|F2 HTTPS link token| GW
  PP([Payment provider]) -->|F3 HTTPS webhook HMAC| GW
  subgraph SVC [TB2 service network]
    GW -->|F4 mTLS + JWT| INV[invoice-service]
    GW -->|F5 mTLS + JWT| PAY[payout-service]
    INV -->|F6 SQL| DB[(PostgreSQL)]
    PAY -->|F7 SQL| DB
    INV -->|F8 queue| PDF[pdf-renderer]
    PDF -->|F9 put object| OBJ[(object storage)]
    INV -->|F10 queue| MAIL[email worker]
  end
  PDF -->|F11 outbound fetch of logo URL| NET[(Internet)]
  CI([CI pipeline]) -->|F12 deploy| SVC
  OPS([Support operator]) -->|F13 SSO admin console| GW
```
Trust boundaries: TB1 internet to gateway (F1, F2, F3, F13); TB2 gateway to service network (F4, F5); TB3 service network to internet (F11); TB4 CI to cluster (F12).

## 4. Threat register (excerpt)
Scale: likelihood 1 (needs insider plus rare conditions) to 5 (any authenticated user, trivial); impact 1 (nuisance) to 5 (cross-tenant financial or regulated disclosure). Risk = L x I; High >= 15, Medium 8-14, Low <= 7.

| ID | Element | Category | Abuse case | Tactic | L | I | Risk | Control | Verification |
|---|---|---|---|---|---|---|---|---|---|
| T1 | F4, INV | Elevation of privilege | Tenant A member calls GET /invoices/{id} with tenant B id | Collection | 4 | 5 | 20 High | Repository methods require tenant_id from verified token; ids are random UUIDs | Cross-tenant matrix test returns 404 for every object type |
| T2 | F5, PAY | Spoofing / EoP | Stolen session of a member changes payout details | Credential Access, Impact | 3 | 5 | 15 High | Owner role only; step-up MFA within 5 minutes; notify all owners; 24h payout hold after change | Test non-owner gets 403; test stale auth demands step-up; alert fires on change |
| T3 | F3 | Spoofing / Tampering | Attacker posts forged webhook marking invoice paid | Defense Evasion | 3 | 4 | 12 Medium | HMAC verification with constant-time compare, timestamp tolerance, idempotency on event id | Unit test rejects bad signature, stale timestamp, replayed id |
| T4 | F11, PDF | Information disclosure | Tenant sets logo URL to cloud metadata address; renderer fetches it | Discovery, Credential Access | 3 | 5 | 15 High | Fetch logo at upload time via egress proxy with allowlisted schemes, resolved-IP denylist for private ranges, no redirects; renderer has no network egress | Test that 169.254.169.254, 10.0.0.0/8, IPv6 loopback and DNS-rebinding hostnames are rejected |
| T5 | F2 | Information disclosure | Brute-force invoice link tokens | Collection | 2 | 3 | 6 Low | 128-bit random tokens, rate limit per IP, expiry | Token entropy check, rate-limit test |
| T6 | F1, GW | Denial of service | One tenant triggers bulk PDF generation of 100k invoices | Impact | 3 | 3 | 9 Medium | Per-tenant queue quotas, max batch size, back-pressure | Load test shows other tenants' p95 unaffected |
| T7 | F13 | Repudiation / EoP | Support operator impersonates tenant and edits payout | Privilege Escalation | 2 | 5 | 10 Medium | Impersonation is read-only; edits require tenant owner; all impersonation audited with ticket id | Test write calls under impersonation return 403; audit record present |
| T8 | F12 | Tampering | Compromised dependency or CI step injects code into image | Initial Access (supply chain) | 2 | 5 | 10 Medium | Pinned dependencies, provenance attestation, signed images verified at admission | Admission policy test rejects unsigned image |
| T9 | INV | Tampering | Customer edits amount in hosted payment form | Impact | 4 | 3 | 12 Medium | Amount computed server-side from invoice; client value ignored | Test tampered amount is ignored |
| T10 | DB | Information disclosure | SQL injection through invoice search filter | Collection | 2 | 5 | 10 Medium | Parameterised queries; sort column chosen from allowlist | Static rule plus test with injection payloads in search and sort |

## 5. Attack tree for objective O2
```text
GOAL: Payout of tenant X sent to attacker account
  OR 1 Change payout details legitimately-looking
     OR 1.1 Take over an owner account
        1.1.1 Credential stuffing (mitigated: rate limit + breached-password check + MFA required for owners)
        1.1.2 MFA fatigue / phishing of one-time code (partially mitigated: phishing-resistant passkeys offered, not mandatory)
        1.1.3 Account recovery abuse via support (control: recovery requires existing second factor or verified identity process)
     OR 1.2 Use a member account
        1.2.1 Call PUT /payout-details as member (mitigated: owner-only, tested)
        1.2.2 Mass-assign role=owner on profile update (mitigated: allowlisted writable fields)
  OR 2 Modify payout row directly
     AND 2.1 Obtain SQL write access (T10 SQLi or leaked DB credential)
         2.2 Evade payout-change notification (notifications triggered by service, so direct DB write bypasses them -> add DB trigger audit or periodic reconciliation)
  OR 3 Insider (support) edits payout (T7)
```
Finding from the tree: path 2.2 shows detection relies on the application path. Decision: add a database-level audit table written by trigger and a daily reconciliation job comparing payout destinations to the last approved change.

## 6. Tactic mapping and detection gaps
| Threat | Tactic | Detection data source | Status |
|---|---|---|---|
| T2 | Credential Access | login failure rate per account and per IP, new-device logins for owners | exists |
| T2 | Impact | payout change events, hold queue | added |
| T4 | Discovery | egress proxy denials to private ranges | missing -> ticket |
| T8 | Initial Access | admission controller denials, provenance mismatches | exists |

## 7. Assumptions
| Assumption | Owner | Verification |
|---|---|---|
| Service network is not reachable from internet except via gateway | platform team | Network policy test plus external scan |
| JWT from gateway is the only identity source for services | invoices team | Code review that services reject requests without a valid JWT |
| Payment provider signs every webhook | payments team | Provider configuration review |

## 8. Derived requirements and tests (handed to security testing)
1. All tenant-scoped repository methods take tenant_id as a mandatory parameter sourced from the verified token; cross-tenant matrix test for invoices, customers, PDFs, payout settings.
2. Payout change requires owner role and authentication within the last 5 minutes; tests for member, stale owner, fresh owner.
3. Webhook handler rejects invalid HMAC, timestamps outside tolerance and duplicate event ids.
4. Outbound fetches go through the egress proxy; SSRF payload suite runs in CI against the logo upload endpoint.
5. Per-tenant PDF queue quota; load test with one noisy tenant.

## 9. Maintenance triggers
Update this model when: a new route or consumer is added; a new data class is stored; the identity provider or token format changes; a new third party is integrated; an incident or High finding occurs; or at least every six months for this High-impact system.
