# Legal hold and migration controls

Procedures for preserving information when litigation, investigation, audit or regulatory inquiry is reasonably anticipated, and for moving records between systems without losing evidential value. Legal hold decisions belong to qualified counsel; this reference describes the operational controls that implement them.

## 1. When a hold is needed

Counsel decides. Typical triggers that should be escalated to counsel immediately:
- Receipt of a claim, demand letter, lawsuit, subpoena or regulator request.
- Internal investigation into misconduct, fraud or a serious incident.
- A credible threat of litigation (customer dispute escalating, terminated employee alleging wrongdoing).
- A security or privacy incident likely to lead to claims or regulatory scrutiny.
- Audit or inspection notice requiring production of records.

Jurisdictions differ on when the duty to preserve arises and on sanctions for failure (jurisdiction-specific; confirm locally). When in doubt, ask counsel before any deletion in the affected area.

## 2. Hold lifecycle

| Stage | Activities | Evidence |
|---|---|---|
| Initiate | Counsel defines matter, scope (subjects, date range, record types), custodians and systems | Hold memo with matter ID |
| Identify | Records team maps custodians to systems: mailboxes, chat, file shares, SaaS, devices, paper, backups, third parties | Data map for the matter |
| Preserve | Suspend lifecycle deletion for scope; apply in-place hold or collect to secure store; disable auto-delete on devices if needed | System configuration records, screenshots or logs |
| Notify | Send hold notice to custodians and system owners in plain language | Notice copy, distribution list |
| Acknowledge | Track acknowledgements; chase non-responders; escalate | Acknowledgement log |
| Maintain | Periodic reminders; add new custodians; handle leavers (preserve their data before account deletion) | Reminder log, leaver checks |
| Release | Only on written counsel authority; notify custodians; resume normal retention (items past eligibility become eligible for disposition review) | Release memo, notices |

## 2a. Hold notice content

- Matter name or neutral reference (avoid disclosing privileged detail).
- What to preserve: categories, subjects, date range, formats including chat, texts, personal devices used for work, paper notes.
- What not to do: delete, alter, move to personal accounts, wipe devices.
- That normal deletion schedules are suspended for this material.
- Who to contact with questions; that the notice remains in force until written release.
- Request for acknowledgement by a date.

## 3. System preservation checks

- Confirm the hold mechanism covers all item types in each system (messages, attachments, edits, deleted items, versions).
- Confirm retention policies with automatic deletion cannot override the hold; test with a sample item.
- Confirm departing-employee processes check the hold register before account or device deletion.
- For third-party systems, send written preservation requests per contract and confirm acknowledgment.
- Backups: counsel decides whether backup media must be suspended from rotation; it is usually costly, so scope narrowly and document the decision.

## 4. Hold register fields

Matter ID, counsel owner, issue date, scope description, custodians, systems, preservation method per system, notice dates, acknowledgement status, reminders, last review date, release date and authority.

Review every open hold at a fixed interval with counsel; holds left open after matters close create indefinite retention and privacy exposure.

## 5. Collection integrity

- Collect with tools that preserve metadata (sender, recipients, timestamps, authors, file system dates).
- Compute and record cryptographic hashes at collection; recompute on transfer.
- Maintain chain-of-custody records: who collected what, when, from where, how stored and to whom transferred.
- Store collections in access-restricted locations; log access.

## 6. Migration planning

Migrations (repository consolidation, cloud move, vendor exit, decommissioning) are a high-risk moment for records.

1. **Inventory source**: record classes, volumes, formats, metadata fields, versions, permissions, holds, audit history.
2. **Decide disposition before moving**: items past retention with no hold may be disposed of under normal approval rather than migrated; items under hold move with hold intact or stay preserved in source.
3. **Map metadata**: field-by-field mapping including dates (created, modified, declared), authors, class, retention trigger, hold flags, permissions and relationships (attachments, parent-child, versions).
4. **Preserve integrity evidence**: export checksums, item counts by class and audit logs; decide how audit history will be carried (migrated, exported to a preserved archive, or source retained read-only).
5. **Formats**: convert only to open or widely supported formats suited to the retention period; record conversions as events; keep originals where authenticity depends on the native format.
6. **Test migration** on a representative sample including edge cases (large files, special characters, long paths, encrypted items, items under hold).
7. **Validate production migration**: reconcile counts and checksums per class; sample-open items; verify permissions by testing access as users in and out of groups; verify retention and hold metadata applied in target.
8. **Sign-off**: record owner and records manager approve validation results.
9. **Decommission source** only after sign-off, with holds resolved or transferred, and media sanitized per the disposition reference.

## 7. Migration validation checklist

| Check | Method | Pass criterion |
|---|---|---|
| Counts per class | Source vs target report | Equal, or differences explained (approved disposition, known exclusions) |
| Content integrity | Checksum comparison | 100% match for files where bitstream is preserved |
| Metadata | Field comparison on sample and automated rules | Required fields populated and equal |
| Permissions | Access tests with test accounts | No broader access than source unless approved |
| Retention and holds | Query target for class and hold flags | Correct for all migrated items |
| Versions and relationships | Sample checks | Version history and attachments intact |
| Rendering | Open sample per format | Readable and complete |

## 8. Common pitfalls

- Hold notices sent but systems not configured; deletion continues automatically.
- Chat and mobile messages omitted from scope.
- Leavers' mailboxes deleted under standard offboarding while on hold.
- Migration resets created/modified dates, destroying evidential context.
- Permissions flattened during migration, exposing restricted records to wider audiences or search indexes.
- Source decommissioned before validation sign-off.
