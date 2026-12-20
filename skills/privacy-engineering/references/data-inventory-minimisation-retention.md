# Data Inventory, Minimisation and Retention

Procedures and templates for turning privacy principles into verifiable system properties. Legal conclusions (lawful basis, notification, transfer mechanisms) require qualified review; this reference covers the engineering side.

## 1. Data inventory
Minimum record per processing activity:

| Field | Example |
|---|---|
| Activity | Order fulfilment |
| Data subjects | Customers |
| Data categories | Name, delivery address, email, order items |
| Special or sensitive categories | None (flag health, biometrics, children, precise location, financial, government ids) |
| Purpose(s) | Deliver orders; handle returns |
| Lawful basis (from counsel) | Contract |
| Sources | Checkout form, payment provider callback |
| Stores | `orders` DB, `search-orders` index, warehouse `fact_orders`, app logs, backups |
| Recipients and processors | Courier, payment provider, email service |
| Transfers | Region A to region B (mechanism per counsel) |
| Retention | 6 years for invoices; addresses 90 days after delivery |
| Owner | Commerce team |

Keeping it accurate:
- Annotate schemas and event definitions with classification and purpose; generate the inventory from annotations.
- Fail CI when a new column or event field lacks classification.
- Reconcile quarterly with infrastructure inventory (new buckets, databases, SaaS tools).

## 2. Minimisation review
For each field ask, in order:
1. Is it needed for a stated purpose? If not, do not collect.
2. Can a less identifying form serve the purpose? (age band, year, city, truncated postcode, rounded coordinates, boolean "over 18")
3. Can it be computed and discarded (on-device, at ingestion) rather than stored?
4. Can it be stored separately from identifiers?
5. Can it expire sooner?

Record decisions in the inventory so later reviewers see the rationale.

## 3. Pseudonymisation and anonymisation
| Technique | Reversible by holder | Personal data? | Typical use |
|---|---|---|---|
| Tokenisation via vault | Yes (vault lookup) | Yes | Payments, support tooling |
| Keyed hash (HMAC with secret key) | Re-linkable by key holder | Yes | Joining datasets, analytics ids |
| Unkeyed hash of identifier | Effectively yes (enumeration) | Yes | Avoid for low-entropy identifiers |
| Encryption | Yes (key holder) | Yes | Storage protection |
| Generalisation and suppression | Partially | Often still yes | Reporting |
| Aggregation with thresholds | Usually no | Possibly no | Dashboards, public statistics |
| Differential privacy | No, within a privacy budget | Can be no | Statistics and some ML |
| Synthetic data | Depends on generator leakage | Assess | Testing |

Rules:
- Treat anything the organisation can re-link as personal data.
- Rotate pseudonymous analytics ids per period where long-term linkage is unnecessary.
- Keep keys for keyed hashing in a key management service with access separate from analysts.
- Anonymisation claims require a documented re-identification risk assessment that considers linkage with other available datasets, outliers and small groups.

## 4. Retention and deletion propagation
Retention schedule per store:

| Store | Retention | Mechanism |
|---|---|---|
| Primary database | Account lifetime + 90 days | Scheduled job deletes closed accounts |
| Search index | Mirrors primary | Delete event consumer; nightly reconciliation |
| Cache | Minutes | TTL |
| Warehouse | 25 months for behavioural events | Partition drop |
| Application logs | 30 days | Log store retention |
| Backups | 35 days | Expiry; deleted subjects not restored (re-apply deletions after restore) |
| Processors | Per contract | Deletion API call or documented process |

Deletion propagation design:
- Emit a durable `subject.deleted` event; every store owner consumes it; record completion per store.
- Use tombstones and reconciliation jobs to catch missed deletes.
- After a backup restore, replay the deletion log before returning the system to service.
- Report deletion completion with evidence (per-store confirmation) for audit.
- Legal holds override deletion only through an explicit, recorded hold.

## 5. Impact assessment structure
Trigger when processing is high risk: large scale, sensitive categories, systematic monitoring, profiling or automated decisions with significant effects, new technologies (including AI), combining datasets, or vulnerable subjects.

Sections:
1. Description: purposes, data, subjects, flows, technologies, processors.
2. Necessity and proportionality: why each data element is needed; less intrusive alternatives considered.
3. Risks to individuals: likelihood and severity for unauthorised access, re-identification, discrimination, loss of control, chilling effects, inaccurate inference.
4. Controls: technical and organisational measures mapped to each risk.
5. Residual risk and sign-off: accountable owner, privacy and legal review, consultation decisions.
6. Review triggers: changes in purpose, data, vendor, geography or model.

## 6. Privacy in logs, telemetry and analytics
- Log allow-list per service; reject or drop unknown fields.
- Never log: passwords, tokens, full card numbers, full request bodies, raw query strings, free-text user content by default.
- Replace identifiers with pseudonymous ids; keep a restricted mapping only if investigations need it.
- Scrub URLs (path parameters and query strings) before logging.
- Error tracking: disable automatic capture of request bodies, cookies and local variables, or scrub them.
- Analytics: define an event catalogue; server-side collection; IP truncation; no cross-site identifiers; minimum thresholds on reports.
- Periodically scan log and analytics samples with detectors for emails, phone numbers, government ids, tokens and coordinates; treat findings as defects.
- Separate retention: raw logs short, aggregated metrics longer.

## 7. Privacy in AI features
- Do not send personal data to model providers unless the purpose, contract and data handling terms allow it.
- Redact or pseudonymise before prompts where the task permits.
- Scope retrieval and agent memory per user; support deletion of memory and indexed documents.
- For training or fine-tuning, document lawful basis, minimise, deduplicate, test for memorisation of rare strings, and record how deletion requests are handled.
