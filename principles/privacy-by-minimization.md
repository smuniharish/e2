# Privacy by minimization

## A. Principle definition

**Definition:** For every specified, legitimate purpose, collect, derive, retain, expose, share and process only the personal data that the purpose actually needs, at the lowest identifiability and precision that still serves it, for no longer than it needs, and make that the default rather than an option the individual or operator must choose.

**Requires:** A stated purpose for each data element before collection; a necessity justification per field; preference for coarser, aggregated, pseudonymous or on-device alternatives; a retention period and deletion trigger for every store, including copies, logs, backups and derived datasets; minimized exposure in interfaces, exports, logs, analytics and AI prompts; and re-assessment when purpose, scope or technology changes.

**Prohibits or discourages:** "Collect now, find a use later"; optional fields that are always populated; copying production personal data into test, analytics or training environments by default; logging full request bodies; sending identifiers to analytics or AI vendors without need; indefinite retention "in case"; treating encryption, access control or pseudonymization as a reason to keep data that has no purpose.

**Boundaries:** This principle decides whether personal data should exist, in what form and for how long. Who may access the data that remains is governed by [Least privilege](least-privilege.md); how data is checked as it enters or leaves a system is governed by [Security at trust boundaries](security-at-trust-boundaries.md). Lawful basis, notices and data-subject rights depend on applicable law and need qualified legal review.

**Does not mean:** Refusing to collect data needed to deliver, secure or audit a service; deleting records that law requires to be kept; degrading safety by removing information clinicians, investigators or responders genuinely need; or claiming that data is anonymous because names were removed.

## B. Rationale and foundations

Data that is never collected cannot be breached, subpoenaed, misused, leaked through a log, memorized by a model or mishandled by a processor. Every additional field, copy and retention year adds exposure, operational cost and compliance burden, while its value is often speculative. Minimization is also one of the few privacy controls that keeps working when other controls fail: encryption keys leak, access reviews lapse and vendors are breached, but a dataset that holds only a postcode district instead of a full address limits harm no matter what goes wrong.

Minimization is a legal principle in many jurisdictions, not only good practice. The EU General Data Protection Regulation requires that personal data be adequate, relevant and limited to what is necessary (Article 5(1)(c)), collected for specified purposes (Article 5(1)(b)), kept in identifiable form no longer than necessary (Article 5(1)(e)), and that only necessary data be processed by default (Article 25(2)). NIST SP 800-53 Rev. 5 includes controls to limit personally identifiable information elements and to minimize its use in testing, training and research, and the NIST Privacy Framework treats disassociated and minimized processing as a core protective outcome. These sources agree that minimization must be designed in and verified, not asserted in a policy.

**Short-term risks of ignoring it:** larger breaches and higher notification costs; personal data appearing in logs, tickets, analytics tools and AI prompts; data-subject requests that cannot be fulfilled because nobody knows where data lives; regulatory findings for excessive collection or retention.

**Long-term risks:** data stores that nobody dares delete; models trained on data that individuals later ask to remove; erosion of customer and employee trust; costly retrofits when regulation or contracts tighten; secondary uses creeping in because the data was already there.

## C. Scope and applicability

**Applies:** Product forms and sign-up flows; telemetry, logging and tracing; analytics and marketing tracking; HR, payroll and recruitment records; customer support tickets and call recordings; data warehouses and lakes; test and development environments; AI training data, retrieval indexes, prompts and agent memory; exports to vendors, partners and auditors; backups and archives; physical records and devices at disposal.

**Does not apply:** Data that does not relate to identifiable people (though confidentiality may still require similar restraint for commercial data); records whose retention or content is fixed by law, where minimization applies only to any surplus beyond the legal requirement; aggregate statistics that meet a documented anonymization test.

**High-risk contexts:** Special-category or sensitive data (health, biometrics, ethnicity, sexual life, religion, union membership), children's data, precise location, financial account data, employee monitoring, profiling and automated decisions, large-scale combination of datasets, model training on user content, and cross-border transfers.

**Requires qualified human judgment:** Determining lawful basis and legal retention obligations; deciding whether data is anonymous or only pseudonymous; conducting a privacy or data protection impact assessment for high-risk processing; balancing minimization against fraud prevention, safety or litigation-hold needs; approving new purposes for existing data.

## D. Preconditions and required context

- A stated purpose for the processing, written before design, specific enough to test whether a field is necessary.
- A data inventory covering data subjects, categories, sources, stores, recipients, processors, locations and retention.
- Applicable legal and contractual requirements, including mandatory retention periods and legal holds, confirmed with qualified reviewers.
- Knowledge of all downstream copies: replicas, caches, search indexes, warehouses, logs, backups, vendor systems and model artefacts.
- Classification rules that identify special-category and high-risk data.
- Technical options available for minimizing: coarsening, aggregation, pseudonymous keys, tokenization, on-device processing, time-to-live and partition expiry.
- An owner for each store who can approve retention and deletion.

## E. Decision framework

1. State the purpose in one sentence and name the decision or service it enables.
2. For each data element, ask whether the purpose fails without it; if not, do not collect it.
3. For each element kept, choose the least identifying and least precise form that still serves the purpose (age band, region, hashed key, aggregate, on-device result).
4. Decide where it may flow: list every system, vendor, log and prompt that will receive it, and remove flows that the purpose does not require.
5. Set retention: a period tied to the purpose or legal obligation, a deletion trigger, and how deletion reaches every copy.
6. Set exposure: which fields each role, screen, API response, export and report shows; mask by default.
7. Check whether the processing is high risk; if so, complete an impact assessment before launch.
8. Test that minimization holds: seeded personal data does not appear where it should not, and deletion removes it from every store.

| Need | Minimized option | Watch out for |
| --- | --- | --- |
| Verify age eligibility | Store "over threshold: yes/no" and verification date | Retaining copies of identity documents |
| Regional analytics | Postcode district or region, aggregated with minimum group size | Small groups that re-identify individuals |
| Join records across systems | Keyed pseudonymous identifier with separately held key | Unkeyed hashes of emails or phone numbers are reversible |
| Debug a production issue | Time-bound, audited access to the specific record | Bulk exports to laptops or tickets |
| Train or evaluate a model | Minimized, deduplicated, lawfully sourced subset with memorization testing | Deletion requests that cannot reach trained weights |
| Test environment | Synthetic or irreversibly masked data | "Temporary" production copies that persist |

**Escalate when:** a proposed use differs from the purpose for which data was collected; special-category, children's or precise-location data is involved; data will be used to train or fine-tune a model; data will cross borders or go to a new processor; retention beyond the defined period is requested; deletion cannot reach a copy (backups, model weights, third parties); someone claims data is anonymous.

**Record:** purpose statement, field-by-field necessity decision, chosen form for each element, data flows and recipients, retention periods and deletion mechanisms, exposure rules, impact assessment outcome where required, legal review references, and the test evidence for minimization and deletion.

## F. Implementation and execution guidance

- **Responsibilities:** The product or process owner states the purpose and defends necessity; engineering implements forms, schemas, retention and deletion; the privacy or data protection function advises and reviews high-risk processing; legal counsel confirms lawful basis and mandatory retention; data stewards maintain the inventory; vendors are bound by contract to the same limits.
- **Documentation:** Annotate schemas and event catalogues with purpose, classification and retention so the inventory can be generated from code; keep the record of processing, impact assessments and retention schedule in version-controlled or governed repositories.
- **Review and approval:** Require privacy review for new data elements, new purposes, new recipients, new AI uses and any extension of retention; approval of high-risk processing rests with the accountable business owner after advice from the privacy function.
- **Monitoring:** Scan logs, tickets, analytics payloads and prompts for personal data patterns; alert on stores without a retention setting; track deletion-job success and backlog; review vendor data-processing reports.
- **Minimize at the source:** Redact or pseudonymize at the point of capture (in the logging library, the form, the SDK), not in a downstream clean-up job that runs after copies already exist.
- **Prefer expiry to deletion jobs:** Time-to-live settings, partition drops and short-lived buckets fail safe; ad hoc delete scripts fail silently.
- **Minimize AI context:** Send models only the fields a task needs, strip identifiers from retrieval corpora where possible, scope agent memory per user, and keep raw prompts and outputs under the same retention as the source data.

## G. Real-world examples

**Correct application:** A food-delivery app needs to know whether customers are old enough to order alcohol. Instead of storing scans of identity documents, it uses a verification provider that returns a yes/no result and a timestamp, which the app stores against the account. The provider deletes the document after verification under contract. A later breach of the app's database exposes no identity documents.

**Incorrect application:** A recruitment team's applicant tracking system stores full CVs, interview recordings and assessment notes for all candidates indefinitely because "we may want to re-contact them". Five years later the system holds records on tens of thousands of unsuccessful applicants, a data-subject request takes weeks to answer, and a vendor breach exposes them all. A defined talent-pool consent and a short default retention would have avoided most of it.

**Borderline situation:** A fraud team wants to keep device fingerprints and IP addresses of all customers for two years to detect repeat fraud. Minimization argues for short retention; fraud detection needs history. A defensible design keeps full signals for a short window, retains only keyed pseudonymous fingerprints of confirmed fraud cases for longer, and documents the balance in an impact assessment reviewed by legal counsel.

**High-risk situation:** A hospital wants to use clinical notes to fine-tune a summarization model. Notes contain special-category data about identifiable patients. The project uses a de-identified, minimized subset chosen for the specific summarization task, runs memorization tests, restricts the model to internal use, documents how deletion requests will be handled, and proceeds only after an impact assessment and approval by the data protection officer and clinical governance.

**Conflicting principles:** An incident-response team wants verbose request logging, including bodies, during a security investigation so attackers' actions can be reconstructed - an operability and security need that conflicts with minimization. The team enables body logging only for the affected endpoints, redacts known sensitive fields at the logger, restricts access to the investigation group and sets a 30-day expiry, with the decision recorded in the incident log.

**Harmful mechanical application:** A community health charity applies a rule that no free-text fields may be stored, to avoid capturing unnecessary personal data. Case workers can no longer record safeguarding concerns that do not fit the drop-down options, and a vulnerable client's repeated warning signs go unrecorded. The right response was guidance and periodic review of free-text content, not removing the field that carried essential safety information.

## H. Trade-offs and limitations

**Benefits:** Smaller breach impact; lower storage, processing and compliance costs; faster data-subject request handling; simpler security and access models; reduced risk of function creep and of models memorizing personal data; evidence of good faith to regulators and customers.

**Costs:** Some analyses become impossible or less precise; product teams lose speculative future options; engineering effort for redaction, pseudonymization and deletion propagation; friction in debugging without real data; possible tension with fraud, safety and litigation needs.

**Overapplication:** Removing fields that people need to be served safely or fairly (accessibility needs, safeguarding notes, names in their real form); deleting records that law requires to be kept; aggregating so heavily that discrimination or harm to small groups becomes invisible; refusing all analytics; blocking incident investigations.

**Justified exceptions:** Legal retention obligations; litigation holds; safety and safeguarding records; fraud and security monitoring with a documented, proportionate retention; research with ethics approval and appropriate safeguards; data that individuals explicitly ask the service to keep.

**Exception approval and record:** Exceptions are approved by the accountable business owner after privacy review (and legal counsel where law is involved), recorded with the data, purpose, legal basis, retention, safeguards, approver and review date; legal holds are recorded in the records-management system and released when the matter ends.

## I. Failure modes

### Failure mode: Purpose-free collection
- **Description:** Data is collected because it is easy to capture or might be useful, with no stated purpose.
- **Root cause:** Forms and events designed from available data rather than from decisions; no privacy review at design time.
- **Warning signs:** Fields nobody queries; event schemas with full user objects; "we will figure out analytics later".
- **Consequences:** Unnecessary exposure, unlawful processing in jurisdictions requiring purpose limitation, and later pressure to find uses for the data.
- **Prevention:** Require a purpose statement and per-field necessity check before collection; make optional fields genuinely optional.
- **Detection:** Usage analysis of stored fields; schema reviews against the record of processing.
- **Recovery:** Stop collection of unused fields, delete historical values where lawful, and update notices and the inventory.

### Failure mode: Copies escape retention
- **Description:** The primary store respects retention, but copies in logs, warehouses, caches, exports, tickets, backups or vendor systems persist.
- **Root cause:** Retention designed per system rather than per data element across its flows.
- **Warning signs:** Deletion requests that complete in minutes for a complex estate; no retention setting on analytics tables or log indexes; spreadsheets of customer data in shared drives.
- **Consequences:** Data-subject rights not honored, breach exposure of data believed deleted, regulatory findings.
- **Prevention:** Map flows per element, set retention on every store, and propagate deletion through events or time-to-live.
- **Detection:** Seed test records and verify they disappear everywhere on schedule; scan shared storage for personal data.
- **Recovery:** Purge stale copies, fix the propagation gap, and record whether notification obligations arise.

### Failure mode: Pseudonymization mistaken for anonymization
- **Description:** Data with identifiers replaced by hashes or tokens is treated as anonymous and shared or kept without limits.
- **Root cause:** Misunderstanding of re-identification risk; desire to escape privacy obligations.
- **Warning signs:** Unkeyed hashes of emails or phone numbers; rich quasi-identifiers (birth date, postcode, gender) left in place; "anonymized" datasets shared with partners.
- **Consequences:** Re-identification through enumeration or linkage, unlawful disclosure, loss of trust.
- **Prevention:** Use keyed pseudonymization with separately held keys, coarsen quasi-identifiers, and test anonymization claims against linkage with available datasets.
- **Detection:** Re-identification testing; privacy review of any dataset labelled anonymous.
- **Recovery:** Withdraw shared datasets, treat them as personal data, and reassess the legal position with counsel.

### Failure mode: Personal data leaks into AI context
- **Description:** Prompts, retrieval indexes, agent memory or fine-tuning sets contain personal data beyond what the task needs.
- **Root cause:** Passing whole records or documents to models for convenience; no field-level selection for AI features.
- **Warning signs:** Prompt logs containing full customer profiles; retrieval over unfiltered ticket histories; model outputs reproducing identifiers.
- **Consequences:** Disclosure to model providers or other users, memorization, inability to honor deletion.
- **Prevention:** Select fields per task, redact before indexing, scope memory per user, and apply retention to prompts and outputs.
- **Detection:** Scan prompt and retrieval logs for personal-data patterns; run extraction tests against models.
- **Recovery:** Purge logs and indexes, retrain or document limits for affected models, and review provider data-handling terms.

## J. Verification and acceptance

- Is there a written purpose for the processing, and does each stored field have a recorded necessity decision?
- Is each element held in the least identifying form that still serves the purpose?
- Does every store holding the data, including logs, analytics and backups, have a retention period and working deletion?
- Do interfaces, exports and AI prompts expose only the fields the recipient needs?
- Was an impact assessment completed where processing is high risk, and were its actions implemented?
- Have claims of anonymization been tested and reviewed?

**Evidence required:** Data inventory or record of processing, schema annotations, field-level necessity decisions, retention schedule, deletion test results with seeded records, redaction tests for logs and telemetry, impact assessment where required, legal review references and vendor contract terms.

**Accept when:**
- Every collected field maps to a stated purpose.
- Seeded personal data is absent from logs, analytics and prompts where it should not appear.
- Deletion tests show removal from all mapped stores within the defined time.
- High-risk processing has an approved impact assessment.

**Reject when:**
- Fields are collected "for future use" without a purpose.
- Production personal data is present in test or development environments without approval.
- Any store holding personal data has no retention or deletion mechanism.
- Data is described as anonymous without a re-identification assessment.

## K. Metrics and indicators

- **Field necessity coverage:** Proportion of stored personal-data fields with a recorded purpose and necessity decision, from the inventory and schema annotations. **Misuse risk:** Teams can write vague purposes to reach full coverage; sample-review the quality of justifications.
- **Retention compliance:** Proportion of stores with a configured retention period, and volume of records older than their period, measured by scheduled queries. **Misuse risk:** Stores missing from the inventory are invisible to this metric; reconcile with infrastructure discovery.
- **Deletion completion time:** Time from deletion trigger (request or expiry) to confirmed removal across all mapped stores, measured with seeded records. **Misuse risk:** Measuring only the primary store overstates success.
- **Personal data in logs and prompts:** Detected occurrences per period from automated scanning. **Misuse risk:** Detection rules miss formats they do not know; a low count is not proof of absence.

**Limitations:** Metrics cannot judge whether a stated purpose is legitimate or whether the chosen form is truly the minimum; legal adequacy needs qualified review; metrics over large estates depend on inventory completeness.

## L. Relationships with other principles

- [Least privilege](least-privilege.md) restricts access to the data that minimization keeps.
- [Security at trust boundaries](security-at-trust-boundaries.md) prevents unnecessary data from crossing into logs, vendors and prompts.
- [Human oversight for high-impact decisions](human-oversight-for-high-impact.md) applies when minimized data feeds profiling or automated decisions about people.
- [Stakeholder impact is system impact](stakeholder-impact-is-system-impact.md) frames data subjects as stakeholders whose exposure is a system cost.
- [Operability is part of design](operability-is-part-of-design.md) shapes how much diagnostic data operations genuinely need.

**Precedence:**
- Legal obligations to retain or disclose data override minimization within their scope; keep only what the obligation requires.
- Safety and safeguarding needs override minimization when removing data would put people at risk; record the justification.
- Minimization overrides convenience, speculative analytics and "future option" arguments.
- When minimization conflicts with security investigation needs, allow time-bound, access-restricted expansion with automatic expiry rather than permanent extra collection.

## M. Related E2 knowledge

- Skills: [privacy-engineering](../skills/privacy-engineering/SKILL.md), [data-engineering](../skills/data-engineering/SKILL.md), [document-record-management](../skills/document-record-management/SKILL.md), [observability-engineering](../skills/observability-engineering/SKILL.md), [llm-agent-security](../skills/llm-agent-security/SKILL.md), [talent-acquisition](../skills/talent-acquisition/SKILL.md).
- References: [Data inventory, minimisation and retention](../skills/privacy-engineering/references/data-inventory-minimisation-retention.md); [Retention schedule and disposition](../skills/document-record-management/references/retention-schedule-and-disposition.md).
- Workflows: [data-to-decision](../workflows/data-to-decision.json) (privacy controls during data acquisition), [hire-to-retire](../workflows/hire-to-retire.json) (privacy-respecting sourcing and record keeping), [asset-to-retirement](../workflows/asset-to-retirement.json) (sanitization at disposal).
- Jurisdictions: [European Union](../jurisdiction/european-union.json), [United Kingdom](../jurisdiction/united-kingdom.json), [India](../jurisdiction/india.json).
- Sectors: [Healthcare provider](../sectors/healthcare-provider/README.md) for clinical and special-category data.
- Scenarios: `PRN-privacy-by-minimization-01`, `PRN-privacy-by-minimization-02`, `PRN-privacy-by-minimization-03`.
- Claims: `CLM-001` (GDPR lawful basis under Articles 6 and 9).

## N. Evidence and references

- **legal-regulatory** (source: gdpr-regulation) - Articles 5(1)(b), 5(1)(c) and 5(1)(e) (purpose limitation, data minimization, storage limitation) and Article 25(2) (data protection by default) support the core requirements; Article 35 supports impact assessment for high-risk processing - Applies within the GDPR's territorial and material scope; interpretation needs qualified legal review.
- **normative-standard** (source: nist-sp-800-53) - Controls limiting PII elements and minimizing PII in testing, training and research (SI-12 enhancements) and PII inventory (PM-5(1)) support field-level necessity and test-data rules - US federal baseline; voluntary elsewhere.
- **professional-guidance** (source: nist-privacy-framework) - Treats data processing management, disassociated processing and data minimization as protective outcomes alongside security - Voluntary framework; does not replace law.
- **professional-guidance** (source: nist-sp-800-88) - Media sanitization guidance supports verified destruction of data at disposal - Program-level guidance; device techniques must be confirmed.
- **professional-guidance** (source: owasp-llm-top10) - Sensitive information disclosure risk supports minimizing personal data in prompts, retrieval and training - LLM threat list; check current edition.
- **e2-recommendation** - The decision table, the field-by-field procedure, the AI-context guidance, the failure modes, the precedence rules and the metrics are E2's own synthesis; they are not legal advice and must be combined with jurisdiction-specific review.
