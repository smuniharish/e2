# Re-indexing approval gate

Load this reference before rebuilding or mutating a retrieval index that serves users: a full re-index, a change of embedding model or revision, a chunking or parser change, a bulk deletion or a change to access-control metadata. It complements the migration steps in [Embeddings and reranking](embeddings-and-reranking.md); this file decides when a human must approve and what they must see.

## 1. When approval is needed

**Should:** Require a named human approver before cutover when any trigger below applies. Routine incremental updates that add or edit documents through the normal pipeline, with unchanged model, chunker and metadata schema, do not need the gate.

| Trigger | Why it needs a human |
| --- | --- |
| The target is a production corpus or an index shared by several applications | Every consumer sees the change at once |
| Access-control metadata changes (ACL fields, tenant keys, group mappings, inheritance rules) | A mistake exposes restricted documents or hides permitted ones |
| Deletions: bulk removals, retention purges, legal or privacy erasure | Missed tombstones keep deleted content retrievable; over-deletion loses data |
| Embedding model, model revision, dimension or quantisation change | Vectors from different models are not comparable; the whole index changes behaviour |
| Chunking, parsing or enrichment change that rewrites most chunks | Citations, chunk ids and answer behaviour shift together |
| Estimated cost or run time above the threshold the owner has set | Spend and capacity need budget authority |

Set the cost threshold (money, GPU hours or wall-clock time) in the index's runbook before it is needed, not during the change.

## 2. Evidence the approver sees

**Should:** Present all of the following in one change record; a missing item blocks approval unless the approver records why it does not apply.

1. **Offline retrieval comparison.** Run the same fixed, versioned query set with graded judgments against the current index and the candidate. Report recall@k at the consumer's k, nDCG@10 and MRR with paired differences and intervals, per slice (language, document type, tenant size, freshness). Include end-to-end answer checks on a sample because better recall can still change answers. State the regression tolerance agreed beforehand.
2. **Permission propagation check.** For a sample of restricted documents and a set of low-privilege and cross-tenant test identities, show that the candidate returns exactly what the current authorisation source allows: no restricted hit for an unauthorised identity, and no permitted document missing. Compare document-level ACL fields between source system and candidate index, not only query results.
3. **Deletion and tombstone handling.** Show that documents deleted in the source are absent from the candidate (count reconciliation plus spot queries for known deleted ids), that erasure requests received during the build are applied before cutover, and that caches, replicas and snapshots holding deleted content are covered.
4. **Cost and time estimate.** Documents and tokens to process, encoder throughput, storage for running two indexes side by side, expected duration and the cost against the threshold.
5. **Rollback plan** (section 3) with the person who can execute it.
6. **Operational checks.** Index size, p50 and p95 query latency at production concurrency, and a model-id assertion that query encoder and index metadata match.

## 3. Rollback

- Build the candidate as a separate index and switch traffic through an alias, routing flag or configuration value, never through an application deployment.
- Keep the previous index intact and readable, with writes mirrored or replayable, for a soak period agreed in the change record (at least one full traffic cycle).
- Define rollback triggers in advance: judged-set regression beyond tolerance, a permission test failure, a rise in zero-result or abstention rate, or latency above budget.
- Rolling back means switching the alias back and replaying writes made since cutover. Test this switch once before cutover.
- A permission or deletion defect found after cutover is a security incident, not only a quality regression: roll back first, then follow the incident process.
- Retire the old index only after the soak period passes, and apply any deletions received meanwhile to both indexes until then.

## 4. Approval record

Record: change id, triggers that applied, approver and time, evidence links (evaluation run ids, permission test output, reconciliation counts, cost estimate), the regression tolerance, soak period, rollback owner, and the final outcome (cut over, rolled back or abandoned). Keep the fixed query set version and index ids so the comparison can be reproduced.
