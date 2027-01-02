# Catalogue contracts and access preflight

Load this reference when documenting source datasets for a data product, designing layered (Bronze, Silver, Gold or raw, cleaned, curated) pipelines, or before an agent or job reads sources or generates data, including synthetic data. General governance and lineage are in [ingestion-and-processing.md](ingestion-and-processing.md) section 5; schema contracts between producers and consumers belong to `data-quality-engineering`; dimensional design to `data-modeling`.

## 1. Catalogue entry per dataset

A catalogue entry is the contract a pipeline or analysis depends on. Record at least:

| Field | Content | Example |
| --- | --- | --- |
| Identity | Dataset name, owner, source system, location, refresh cadence | `orders_raw`, sales-platform team, nightly |
| Business grain | What one row represents, in words | One order line per product per order |
| Keys | Primary key and natural key; uniqueness verified or assumed | `(order_id, line_no)`, verified on 2026-12-15 profile |
| Relationships | Related dataset, join keys, cardinality (1:1, 1:N, N:M) | `orders_raw.customer_id -> customers.id`, N:1 |
| Confidence | Confirmed (verified in data and by owner), inferred (from profiling), or assumed (not yet checked) for each key and relationship | Relationship inferred: 99.7 % of ids match |
| Basis | How the confidence was established: owner statement, profile run id, documentation link | Profile run 2026-12-15-03 |
| Privacy classification | Per column: public, internal, confidential, personal, special category | `email`: personal |
| Profile reference | Link or id of the latest profile (row counts, null rates, distinct counts, ranges), not the raw profile pasted in | Profile store path |
| Known issues | Late data, duplicates, changing codes, backfills | Currency codes changed 2025-03 |

Keep profiles as separate artefacts and link them. Pasting raw profile output into the catalogue copies sample values, which may include personal data, and goes stale.

## 2. Validate the catalogue as code

Store catalogue entries in a machine-readable format in version control and check them in CI:

- every required field present; grain written as a sentence; confidence is one of the allowed values;
- every relationship points to a dataset that exists in the catalogue, with join keys that exist in both schemas;
- any column classified as personal or special category has a documented lawful purpose and access rule;
- assumed relationships used by a production pipeline raise a warning with an owner and a due date to confirm;
- profile references resolve, and profiles older than an agreed age raise a warning.

## 3. Layer boundaries and invariants

| Layer | Contains | Rules |
| --- | --- | --- |
| Bronze (raw) | Data as received, append-only, with load metadata (source, load time, batch id) | No business logic; retained for replay within the retention policy |
| Silver (cleaned, conformed) | Typed, deduplicated, validated records at a defined grain | Validation runs at the Bronze-to-Silver boundary; failed records quarantined with the reason |
| Gold (curated) | Aggregates and data products for consumers | Built only from Silver; metric definitions owned and documented |

Invariants to test for every layer transition:

- **Replay:** rebuilding Silver from Bronze for a past period reproduces the same result.
- **Idempotency:** running the same batch twice does not duplicate or change results.
- **Configuration:** the pipeline fails fast on missing or invalid configuration rather than defaulting silently; the configuration used is logged with each run.
- **Row accounting:** rows in = rows out + rows quarantined + rows deliberately filtered, with counts logged.

## 4. Access preflight record

Before any job, notebook or agent reads source data or writes outputs for a new purpose, complete and get approval for a preflight record:

| Item | Content |
| --- | --- |
| Purpose | What the data will be used for, and the decision or product it serves |
| Sources | Datasets, columns and time range to be read; justification for each personal-data column |
| Outputs | What will be written, where, retention, and who can access it |
| Environment | Where processing runs; whether data leaves the approved boundary (including to external services or models) |
| Minimisation | Columns dropped, aggregation or pseudonymisation applied before use |
| Approver and date | Data owner, and privacy reviewer when personal data is involved |

No source read or output write starts until the record is approved. Changes of purpose, sources or output location need a new approval. For agents, the approved record is the scope; requests outside it are refused and escalated.

## 5. Synthetic data generation

Synthetic data is still derived from real data and needs the same preflight.

1. Approve the preflight, including which real datasets the generator learns from.
2. Define the fidelity needed: which marginal distributions, correlations and business rules (for example order date before ship date) must be preserved for the intended use.
3. Generate, then check fidelity against the real data with the metrics agreed in step 2.
4. Check distinguishability and disclosure risk: no synthetic record should copy or nearly copy a real record, rare combinations should not re-identify real people, and privacy review should sign off when the source contains personal data.
5. Label synthetic datasets clearly in the catalogue, with the generator, version, parameters and source snapshot.

## 6. Validation versus drift

Keep two separate checks with separate alerts:

- **Validation:** does this batch meet the contract (types, keys, nulls, ranges, referential integrity)? Failure blocks promotion.
- **Drift:** has the distribution changed against a reference period (volume, null rate, category mix, numeric distribution)? Drift may be real-world change; it triggers investigation and owner confirmation, not automatic rejection.

Mixing them either blocks real business change or lets broken data through because "it is just drift".

## 7. Failure modes

- Joins built on assumed relationships that are many-to-many in reality, inflating totals.
- Grain undocumented, so two teams aggregate the same table differently.
- Raw profiles with personal data pasted into documentation or tickets.
- Silver built partly from Gold or from another team's extract, breaking replay.
- Agents or notebooks reading production personal data for an unapproved purpose.
- Synthetic data released without disclosure checks, leaking real records.
