# Retention schedule and disposition

Method for researching, writing and applying a retention schedule, and for disposing of records and media defensibly. Retention periods in examples are placeholders for illustration only; they are not legal advice and must be replaced with periods confirmed by qualified counsel for each jurisdiction.

## 1. Schedule structure

| Column | Content |
|---|---|
| Class code | From the classification scheme, e.g. FIN-02 |
| Class title and description | Function-based; list typical record types to help users classify |
| Examples | "Supplier invoices, credit notes, payment approvals" |
| System(s) of record | Where the official record lives |
| Owner | Business role accountable for the class |
| Trigger | Event starting the clock |
| Retention period | Duration after trigger |
| Basis | Legal citation(s) with version/date, or business rationale; interpreter and date |
| Privacy note | Personal data present? Minimisation or earlier deletion of specific fields? |
| Disposition action | Destroy, transfer to archive, review |
| Vital record? | Yes/no (continuity) |
| Format/preservation note | Long-term readable formats, integrity requirements |
| Last reviewed / approved by | Date and approvers |

## 2. Research procedure per class

1. Identify the activity the class evidences and the jurisdictions where it occurs or where records are stored or accessed.
2. Search primary sources: legislation, regulations, regulator rules, licence conditions, tax and accounting requirements, sector codes, limitation periods for claims (relevant to how long evidence may be needed), contract clauses and audit requirements.
3. Record each requirement with citation, effective date and whether it sets a minimum, a maximum or a format requirement.
4. Identify privacy constraints that limit retention of personal data to what is necessary for the purpose.
5. Determine business need (operational reference, analytics, historical value) and who asserts it.
6. Propose the rule: trigger, period, disposition. Choose the longest minimum unless a maximum or privacy limit applies; note the reasoning.
7. Send to counsel and the record owner for approval; store the research file as part of the schedule's own record.

Flag classes with no identified requirement; they default to business need with a modest period and review, not to permanent retention.

## 3. Trigger types

| Trigger | Example classes | Implementation note |
|---|---|---|
| Creation date | Routine correspondence, logs | Easy to automate |
| End of period (financial year, calendar year) | Accounting records | Compute from period-end date, not document date |
| Closure of a matter | Contracts (expiry or termination), cases, projects | Requires an event feed from the business system |
| Personnel event | Employee files after departure | Requires HR system integration |
| Product event | Design history after last unit is withdrawn or supported | Long periods; preservation planning needed |
| Superseded | Policies and procedures after replacement | Keep superseded versions as records for a set period |

Event-based triggers fail silently when the event is never recorded. Monitor classes with open triggers older than expected and ask owners to close them.

## 4. Applying the schedule in systems

- Attach class and trigger metadata at capture, preferably by default per location, workflow or record type.
- Configure lifecycle rules (retention labels, lifecycle policies, archival tiers) to match classes; test them on sample data before broad rollout.
- Use "review before delete" for high-risk classes so an owner confirms disposition.
- For immutable or write-once storage, set retention to the required minimum; check that legal holds can extend but do not get blocked by fixed expiry.
- Apply the same rules to copies in collaboration tools and email where they are records; set shorter convenience-copy rules for non-record duplicates.

## 5. Disposition workflow

1. **Generate** a candidate list from trigger dates and periods.
2. **Exclude** items subject to any legal hold, open request (access request, audit, regulator request) or pending investigation; re-check hold register on the day.
3. **Review**: owner confirms no ongoing business need; records manager confirms schedule rule applied correctly.
4. **Approve** per authority matrix; for high-risk classes, legal approval.
5. **Execute** destruction or transfer, including all copies and backups per backup-expiry policy (records in backups expire with the backup cycle; do not restore them for use after their disposition date).
6. **Sanitize media** where physical or logical media are retired (section 6).
7. **Record**: disposition certificate listing class, batch or item identifiers, date range, quantity, authority, method, performer, witness or verifier and date. Keep the certificate per its own retention rule.

## 6. Media sanitization selection

Sanitization methods:
- **Clear**: logical techniques that protect against simple, non-invasive recovery, typically overwriting user-addressable storage; suitable when media stay within the organization at similar confidentiality.
- **Purge**: physical or logical techniques that make recovery infeasible with state-of-the-art laboratory methods while leaving the media potentially reusable; includes device sanitize commands and cryptographic erase.
- **Destroy**: physical techniques (shredding, disintegration, pulverising, incineration) that make recovery infeasible and the media unusable.

Decision steps:
1. Determine data confidentiality (from classification) and whether media leave organizational control (reuse externally, resale, recycling, return to lessor).
2. Low confidentiality and staying in control: clear may be sufficient.
3. Moderate or high confidentiality, or leaving control: purge; destroy if purge cannot be performed or verified for that media type.
4. Logical or cloud storage where you cannot reach the physical media: cryptographic erase (destroy all copies of the keys, including escrow and backups of keys) combined with the provider's deletion commitments.
5. Follow current media sanitization guidance and the storage-industry sanitization technique standard for the specific device type and interface; verify against the installed device's documented capabilities.
6. Verify: check a representative sample (or every item for high confidentiality) that data are not recoverable using appropriate tools, or confirm physical destruction particle size and witness.
7. Document: certificate including media type, serial number, method, tool and version, verification result, date and performer.

Freshness: media sanitization guidance was revised in 2025; check the current edition and device-specific techniques; last reviewed 2026-12.

Cryptographic erase caveats: it is only as strong as the encryption and key management; if data were written before encryption was enabled or keys were exported, it is not sufficient.

## 7. Paper and physical records

- Use locked consoles and contracted destruction providers with chain-of-custody documentation.
- Specify destruction particle size or method in the contract; audit the provider.
- Transfer of archival records: inventory list, condition check, receipt from the archive.

## 8. Worked example (illustrative periods)

| Class | Trigger | Period | Disposition | Basis (to be confirmed) |
|---|---|---|---|---|
| FIN-02 Accounts payable | End of financial year | 7 years | Destroy | Tax and accounting retention (jurisdiction-specific; confirm locally) |
| HR-05 Personnel file | Employee leaves | 6 years | Review, then destroy | Limitation periods for employment claims; privacy limits on sensitive fields |
| LEG-01 Executed contracts | Expiry or termination | 6 years after, or 12 if executed as a deed | Destroy | Limitation periods (jurisdiction-specific) |
| IT-03 System access logs | Creation | 1 year | Destroy | Security monitoring need; privacy proportionality |
| QMS-01 Superseded procedures | Superseded | 10 years | Destroy | Product liability and audit evidence need |

These figures show how rules are written, not what they should be.

## 9. Audit indicators

| Indicator | Expected |
|---|---|
| Records without class or owner | Trending to zero |
| Classes with no approval or out-of-date review | None |
| Items past eligibility not dispositioned | Explained by holds or approved deferral |
| Disposition without certificate | None |
| Deletions of items under hold | None; any instance is an incident |
