# Enterprise integration and component documentation

Vendor-neutral guidance for connecting business applications (ERP, CRM, billing, HR, warehouse, trading partners) and a template for documenting one component. Product names are deliberately absent; map each choice to the products your organisation already runs.

## 1. Point-to-point versus hub or iPaaS

Direct point-to-point links need one translator for every ordered pair of systems that exchange data: up to n(n-1) for n systems. A hub with a canonical model needs one translator into and one out of the canonical form per system: 2n. With 3 systems both give 6; with 6 systems the counts are 30 and 12. Complexity is only one factor.

| Factor | Favours point-to-point | Favours hub, bus or iPaaS |
|---|---|---|
| Number of connected systems | Two or three, stable | Four or more, or growing |
| Change rate of schemas | Low | Frequent; one change should not ripple to every partner |
| Shared cross-cutting needs | Few | Monitoring, retry, mapping, partner onboarding, audit trail needed everywhere |
| Latency | Strict, synchronous | Tolerates queueing and asynchronous delivery |
| Team capability | No platform team | A team can own the hub as a product, with on-call |
| Vendor risk | Low lock-in appetite | Acceptable, with an exit plan for mappings and flows |

**Should:** record the decision in an ADR with the count of current and planned interfaces, the owner of the hub, the failure behaviour and the exit plan.

**Should:** avoid a hub that holds business rules; keep rules in the system of record and keep the hub to routing, transformation, delivery and monitoring.

## 2. Canonical model and system-of-record mapping

1. List each business entity (customer, product, order, invoice, employee, supplier).
2. For each entity and each attribute group, name exactly one system of record that is allowed to create and change it. Other systems hold read copies.
3. Define the canonical representation: identifiers, required fields, units, currency, time zone, code lists and version.
4. Keep a cross-reference table of identifiers between systems; never match on names or free text alone.
5. Write one mapping per system, in and out of the canonical form, with examples and edge cases (missing values, deletes, merges, historical records).
6. Version the canonical model; additive changes first, breaking changes with a dual-running period.

| Entity | Attribute group | System of record | Consumers | Identifier mapping | Conflict rule |
|---|---|---|---|---|---|
| Customer | Legal name, tax ID | ERP | CRM, billing | ERP id <-> CRM id table | ERP wins; CRM edits raise a task |
| Customer | Contacts, consent | CRM | ERP, marketing | same table | CRM wins |

**Should:** treat a canonical model that grows to contain every field of every system as a failure signal; keep only what crosses boundaries.

## 3. Failed-sync reconciliation and replay (business-facing)

Integration failures are business events: an unsent invoice, an order not picked, a leaver still active. Make them visible to the business owner, not only to engineers.

1. **Detect.** Every flow records counts in and out per run or per period, plus a dead-letter queue for messages that cannot be delivered or transformed, with the original channel, payload reference, error and time.
2. **Reconcile.** On a fixed schedule compare control totals between source and target (record counts, sums of amounts, latest change timestamp) per entity. Differences produce an exception list with owner and age.
3. **Classify.** Data error (fix at source), mapping error (fix mapping, then replay), target unavailable (replay), duplicate (suppress), business rule rejection (route to business owner).
4. **Replay.** Replay only after the cause is fixed. Receivers must be idempotent: a stable message or business key lets the target ignore a message it has already applied. Replay in original order where order matters; record who replayed what and when.
5. **Close.** Re-run the reconciliation; an exception closes only when control totals match. Report open exceptions by age to the business owner.

**Should:** give each flow a business owner who receives the exception report and a documented recovery time target.

**Should:** never "fix" a failed sync by editing the target directly without recording it; the next reconciliation will reopen it or, worse, overwrite it.

## 4. EDI overview

Electronic Data Interchange exchanges structured business documents (orders, invoices, advance ship notices, remittances) between trading partners.

- **Document standards.** ANSI ASC X12 is common in North America; UN/EDIFACT is the United Nations standard used widely elsewhere. Both define message types, segments and code lists; partners add implementation guides that narrow the standard.
- **Transport and security.** AS2 (RFC 4130) carries EDI or XML payloads over HTTP inside MIME, signed and encrypted with S/MIME, with a signed receipt (Message Disposition Notification, MDN) that gives non-repudiation of receipt. Other transports include SFTP and value-added networks.
- **Acknowledgements.** Distinguish transport receipt (for example an MDN) from functional acknowledgement of syntax and from business acceptance (for example an order response). Reconcile all three.
- **Partner onboarding.** Exchange implementation guides, certificates, identifiers and test messages; run a test period with agreed sample documents before production.

**Should:** treat each partner's implementation guide as a versioned interface contract and run it through the same reconciliation as internal flows.

## 5. Component documentation template

Use for any component that another team depends on. Prefer relevance over completeness; a short, current page beats a long, stale one.

| Section | Content |
|---|---|
| Purpose and responsibility | One or two sentences: what it does and what it deliberately does not do |
| Interfaces | Provided and required interfaces: operations, events, data contracts, error behaviour, versioning |
| Lifecycle | How it starts, is configured, scales, is upgraded and is retired; state it owns |
| Dependencies | Upstream and downstream components, data stores, external services; failure impact of each |
| Quality attributes | Measured latency, throughput, availability, security and data classification, with targets |
| Location | Source path, build target, deployment unit, owning team |
| Examples | At least one real call or message taken from source or tests, with the file path it came from |
| Open issues and risks | Known limitations, debt and decisions pending |

**Should:** ground every example and interface description in the current source or tests and cite the path; mark anything not verified as unverified.

**Should:** review the page when the interface or ownership changes, and delete it when the component is retired.
