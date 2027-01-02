# Compliance layer

This layer holds regulatory, contractual, certification, attestation and voluntary frameworks that E2 can map to engineering controls. It is deliberately separate from the [engineering rules](../principles/engineering-rules.json). A law is not a clean-code recommendation, and a standard is not a law.

**Nothing here is legal advice, a compliance determination or a certification.** Packs provide traceable engineering guidance. Interpretation, and any applicability decision with legal effect, needs qualified legal or compliance review.

```mermaid
flowchart LR
    facts[Project facts<br/>data, users, sector, location] --> scope[Framework scope questions<br/>applies_when / not_applicable_when]
    scope -->|applies| req[Pack requirement<br/>provision, status, effective date]
    scope -->|does not apply| na[Recorded not-applicable<br/>with reason]
    req --> ctrl[Engineering control<br/>verification + evidence]
    ctrl --> rule[Engineering rule ENG-*]
    rule --> skill[Skill guidance]
    req --> review{High interpretation risk?}
    review -->|yes| legal[Qualified legal review]
```

## Files

| File | Purpose |
|---|---|
| [`frameworks.json`](frameworks.json) | One entry per instrument. Each records: issuer; instrument type and binding effect; status and the date it was verified; jurisdictions; applicability conditions; sources; and the linked pack if one exists. |
| [`packs/*.json`](packs/) | Requirement packs: scope questions, then requirements with their provision, commencement status, effective date, obligation, engineering controls (control, verification, evidence and ENG rules), skills, sources, interpretation risk and legal-review flag. |

## Classification

`instrument_type` fixes `binding`. The validator rejects any pairing other than these:

| Instrument type | Binding | Examples |
|---|---|---|
| law, regulation, subordinate-rules, regulator-direction | legally-binding (always `legal_review_required`) | GDPR, UK GDPR, DPDP Act and Rules, CERT-In Directions, CCPA/CPRA, HIPAA, EU AI Act, EAA, Section 508, RPwD Act |
| contractual-standard | binding-by-contract | PCI DSS |
| certification-framework | certification-scheme | ISO/IEC 27001, ISO/IEC 27701 |
| attestation-framework | attestation-scheme | SOC 2 (an auditor's attestation report, not a certification) |
| policy-mandate | binding-by-policy | GIGW (binding on Indian government bodies by policy) |
| standard, voluntary-framework, guidance | voluntary | WCAG, EN 301 549, NIST CSF, NIST SSDF |

A voluntary standard can still become mandatory in practice when a law or contract references it, for example WCAG through accessibility laws. Record that link as an applicability condition. Do not reclassify the standard.

## Status and commencement

Framework status is one of: in-force, partially-commenced, enacted-not-commenced, draft, superseded.

Each requirement has its own status:

| Status | Meaning |
|---|---|
| in-force | For laws, the provision applies. For standards, it is in the current published edition. |
| commenced | Applies from the recorded `effective_date`. |
| notified-not-commenced | Notified, but not yet applicable. |
| pending | Commencement is not yet verified. |
| guidance-only | Non-binding guidance. |

Do not treat a notified-not-commenced or pending provision as in force. Staged regimes such as the India DPDP Rules 2025 and the EU AI Act have different dates for different provisions. Check `effective_date` and `status_note` for each requirement.

## Using a pack

1. Answer the pack's `scope_questions` from actual facts. Record frameworks that do not apply, with the reason.
2. For each applicable requirement, implement its engineering controls. Produce the evidence named in `verification` and `evidence`.
3. Use the linked ENG rules and skills for implementation depth.
4. Escalate requirements marked `legal_review_required` or with high `interpretation_risk`.

Compliance requirements cannot be waived through [`../principles/rule-exceptions.json`](../principles/rule-exceptions.json). Inapplicability is a reviewed determination, not an exception.

## Validation and limits

`e2 validate compliance` checks:
- instrument and binding pairs;
- dated statuses, and commencement dates where a provision is commenced;
- that references resolve to registered sources, skills, rules and jurisdictions;
- that every legally binding instrument is flagged for legal review;
- that every jurisdiction file lists its frameworks;
- that every pack is exercised by a tagged evaluation scenario.

It cannot check legal accuracy. Content was authored from primary sources where they were reachable, and it has not been reviewed by lawyers. Known verification gaps are recorded in each pack's requirement notes and in [`../IMPLEMENTATION_STATUS.md`](../IMPLEMENTATION_STATUS.md).
