# Security requirements and verification levels

## 1. Why levels
A single security bar either over-burdens low-risk tools or under-protects critical systems. A three-level model lets teams pick depth by risk, then verify a defined requirement set with pass/fail outcomes.

| Level | Intended for | Character |
|---|---|---|
| 1 - Baseline | Low-risk applications, internal tools with low-sensitivity data, early prototypes exposed to limited users | First layer of defence: controls whose absence is commonly exploited, largely verifiable by testing from outside plus light review |
| 2 - Standard | Most production applications handling personal, financial, business-sensitive data or meaningful transactions | Comprehensive defensive controls across authentication, authorization, data protection, logging and configuration, verified with code review and automated tests |
| 3 - Advanced | Critical systems: high-value financial, health, critical infrastructure, systems whose compromise causes severe harm | Defence in depth, documented architecture-level security decisions, stronger cryptographic and isolation requirements, independent verification |

Selection questions (answer yes to any High-impact item -> at least Level 2; to several -> consider Level 3):
- Does it store or process personal, financial, health or authentication data?
- Is it reachable from the internet or by partners?
- Could misuse move money, change entitlements, or affect safety?
- Is it multi-tenant?
- Would compromise give a foothold into more sensitive systems?
- Do regulations or contracts require demonstrable controls?
Record the chosen level, the answers and the approver.

## 2. Requirement areas to cover
Use the same areas at every level; depth increases with the level.

| Area | Baseline examples | Standard adds | Advanced adds |
|---|---|---|---|
| Architecture and documentation | Trust boundaries known | Documented security decisions for authorization, validation and data sensitivity; threat model maintained | Formal review of security architecture; isolation of high-risk components |
| Input handling and injection | Parameterised queries, output encoding, no unsafe deserialization | Schema validation at all boundaries; safe parser configuration; SSRF controls | Sandboxing of risky processing; allowlist-only egress |
| Authentication | Strong password storage, rate limiting, secure reset | MFA available; MFA for privileged users; breached-password checks | Phishing-resistant MFA for all privileged access; hardware-backed keys |
| Session management | Secure cookie attributes, rotation at login, logout | Idle and absolute timeouts; re-authentication for sensitive actions | Sender-constrained tokens; device binding |
| Authorization | Server-side checks, deny by default | Object, function and property level checks with matrix tests; central policy | Separation of duties, dual control, continuous access review |
| Data protection | TLS for all external traffic | Encryption at rest for sensitive data with managed keys; data minimisation; no sensitive data in logs or URLs | Field-level encryption; key separation per tenant; strict retention |
| Cryptography | Vetted libraries, no hard-coded keys | Approved algorithms and parameters inventory; key rotation | Crypto agility plan; HSM-backed keys |
| Secrets | Secrets not in code | Secret manager, rotation, scoped access | Short-lived dynamic credentials everywhere possible |
| Files and resources | Upload size and type limits | Storage outside web root, content verification, archive limits | Isolated processing, malware scanning |
| API and web configuration | Security headers, no debug in production | CORS allowlist, CSP, rate limits, inventory | Strict CSP with Trusted Types, per-client quotas, mutual TLS for partners |
| Logging and monitoring | Security events logged | Logs protected from tampering, alerts for key tactics | Centralised detection with tested response playbooks |
| Build and dependencies | Dependency scanning | Pinned dependencies, SBOM, protected CI secrets | Provenance attestation, signed artifacts verified at deploy |

## 3. Writing testable requirements
A good requirement is specific, attributable to a threat or level, and has a pass/fail verification.

| Weak | Testable |
|---|---|
| The system shall be secure against injection | All database access uses bound parameters; a CI rule reports zero string-built queries in changed code |
| Users must only see their data | Every invoice, customer and file read filters by the tenant from the verified token; matrix tests assert 404 for other-tenant objects |
| Sessions should time out | Sessions expire after 30 minutes idle and 12 hours absolute; integration test advances the clock and asserts re-authentication |
| Use strong crypto | Data at rest uses AES-256-GCM via the platform KMS; keys rotate yearly; configuration check verifies the key policy |
| Log security events | Login success and failure, MFA changes and permission changes produce structured events with actor, target, result and correlation id, and no credentials; log test asserts fields |

Template:
```text
ID: SEC-AUTHZ-004
Level: 2
Source: threat TM-007, area Authorization
Requirement: Every invoice read and write is restricted to the caller's tenant derived from the verified access token.
Verification: integration matrix tests (tests/security/test_invoice_authz.py); code review of repository layer
Owner: invoices-team
Status: verified at commit <sha> on <date>
```

## 4. Traceability
Maintain a table linking: threat -> requirement -> control (code or configuration location) -> verification (test, scan, review) -> latest result. It answers "is this threat mitigated and how do we know?" and supports audits without separate documentation. Store it in the repository and update it in the same change that alters the control.

## 5. Lifecycle integration
| Lifecycle stage | Security activities |
|---|---|
| Prepare | Define roles and training, security requirements baseline per level, toolchain (scanners, secret manager), and secure environment standards for development and build |
| Design | Threat model, level selection, requirement selection, architecture review for High-risk changes |
| Implement | Secure coding guidance per language and framework, peer review with security focus for sensitive areas, pre-commit secret scanning |
| Build | Pinned and verified dependencies, isolated build runners, SBOM generation, artifact signing |
| Verify | Automated security tests, SAST, SCA, DAST, fuzzing, manual review and pentest by level |
| Release | Gate on new Critical/High findings; configuration baseline checks; exception approvals |
| Operate | Monitoring and alerting, patch SLAs, vulnerability intake, incident runbooks |
| Respond | Root-cause analysis of vulnerabilities, sibling search, regression tests, requirement and threat model updates |

## 6. Maturity improvement
Assess practices across governance, design, implementation, verification and operations on a simple scale (absent, ad hoc, defined, measured). Pick one or two practices per quarter to raise, with measurable targets (for example "100 % of internet-facing services have a threat model updated in the last 12 months", "median time to fix High findings under 30 days"). Avoid attempting every improvement at once.

## 7. Evidence for claims
Before stating that a requirement is met, have at least one of: a passing automated test at a recorded revision, a configuration check output, a code review record with location references, or an external assessment report. Do not claim conformance to a level unless every applicable requirement has evidence or a documented, approved exception.
