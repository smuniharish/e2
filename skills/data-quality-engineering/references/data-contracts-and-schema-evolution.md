# Data Contracts and Schema Evolution

## 1. Contract template
Store contracts as versioned files next to the producing code (YAML or JSON) and generate checks and registry rules from them. A minimal but complete contract:

```yaml
contract: orders.order_placed
version: 3.1.0                 # major = breaking, minor = compatible addition, patch = docs/clarification
status: active                 # draft | active | deprecated (with sunset date)
owner:
  team: checkout-platform
  contact: "#checkout-data"    # escalation channel, not an individual's personal details
consumers: [finance-marts, fraud-scoring, marketing-attribution]
classification: confidential   # contains customer identifiers; no payment card data
purpose: Record each successfully placed order for fulfilment, finance and analytics.
grain: one record per order_id at placement time
keys:
  primary: [order_id]
  dedup_window: 7d
schema:
  format: avro                 # or protobuf, json-schema, table DDL
  fields:
    - {name: order_id,     type: string,  required: true,  semantics: "UUID assigned by checkout"}
    - {name: customer_id,  type: string,  required: true}
    - {name: placed_at,    type: timestamp-millis, required: true, semantics: "event time, UTC"}
    - {name: amount_minor, type: long,    required: true,  semantics: "total in minor currency units"}
    - {name: currency,     type: string,  required: true,  allowed: [USD, EUR, GBP, INR]}
    - {name: channel,      type: string,  required: false, default: null}
quality:
  - {check: unique, columns: [order_id], severity: blocking}
  - {check: range, column: amount_minor, min: 0, max: 100000000, severity: quarantine}
  - {check: freshness, max_delay: 15m, measured: placed_at to availability, severity: alert}
sla:
  availability_target: 99.5% of hours meet freshness
  support_hours: business hours; P1 incidents 24x7
change_policy:
  compatibility: FULL_TRANSITIVE
  breaking_change_notice: 30 days, new major version published in parallel
  deprecation: old major supported for 90 days after successor is active
```

Review questions before approving a contract:
- Is every field's meaning, unit and time zone stated?
- Is the grain unambiguous, and do keys enforce it?
- Are null semantics defined (unknown versus not applicable)?
- Is the sensitive-data classification correct, and does the purpose justify each personal field?
- Are SLA numbers measurable with existing telemetry?

## 2. Compatibility by change type
Assumes a reader schema resolving data written with a writer schema, as in Avro-style resolution; Protobuf and JSON Schema differ in details, so verify with your registry's checker.

| Change | Backward (new reader, old data) | Forward (old reader, new data) | Notes |
|---|---|---|---|
| Add optional field with default | Yes | Yes | Full compatible |
| Add required field without default | No | Yes | New readers cannot fill it for old data |
| Remove field that had a default | Yes | Yes | Full compatible |
| Remove required field without default | Yes | No | Old readers expect it |
| Rename field | No | No | Use alias support if available, or add new and deprecate old |
| Widen numeric type (int to long) | Yes for the promotions the format defines (Avro: int to long, float or double; long to float or double; float to double) | No | Other formats have different promotion rules |
| Narrow type, change unit or meaning | No | No | Semantic break even if types match: new major version |
| Add enum symbol | Yes | Only if the old reader's enum declares a default symbol | New readers know every old symbol; old readers error on the unknown symbol unless their enum has a default |

Rules of thumb:
- Semantic changes (cents to units, local time to UTC, changed grain) are breaking regardless of what the schema checker says.
- Use transitive checks for data that is replayed from the beginning (compacted topics, lakehouse tables with time travel).
- For warehouse tables, additive columns are safe; dropping, renaming or retyping columns requires expand/contract with a deprecation window.

## 3. Versioning and rollout of a breaking change
1. Publish the new major contract as draft; consumers review.
2. Producer emits both versions in parallel (separate topic, table or versioned view).
3. Consumers migrate and confirm by a recorded sign-off.
4. Monitor reads of the old version (query logs, consumer-group lag) until zero.
5. Retire the old version after the deprecation window; archive the contract.

## 4. Enforcement points
| Point | Mechanism |
|---|---|
| Producer CI | Validate schema change against the latest registered version with the contract's compatibility mode; fail the build when incompatible |
| Registry | Compatibility mode configured per subject so runtime registration is also guarded |
| Ingestion | Deserialize strictly; route failures to quarantine or dead-letter with reason |
| Transformation | Generated tests from `quality` clauses |
| Publication | Write-audit-publish gate on blocking checks |
| Catalog | Contract, owner, classification and lineage visible to consumers |

## 5. Lineage and impact analysis
- Capture lineage automatically where possible (transformation framework manifests, query log parsing, open lineage events emitted by orchestrators) rather than hand-maintained diagrams.
- Column-level lineage answers "which dashboards use `amount_minor`?" before a change; table-level is the minimum.
- For a failed check, walk upstream to find the first dataset where the check would also fail (bisect the pipeline) and downstream to list consumers to notify.

## 6. Data incident runbook
| Phase | Actions |
|---|---|
| Detect | Alert from check, monitor or consumer report; open an incident with dataset, symptom, first bad timestamp |
| Triage | Severity by consumer impact (billing, regulatory, customer-facing > internal analytics); assign incident lead |
| Contain | Pause downstream publication or model training; mark datasets as suspect in the catalog; stop the bleeding at the source |
| Communicate | Notify consumers from lineage with what is affected, time range, and workaround |
| Diagnose | Compare against last known good partition; check recent schema, code, config and upstream changes |
| Fix | Correct code or source; add the missing check |
| Recover | Backfill or reprocess the affected range idempotently; rerun all gates; reconcile totals |
| Verify | Consumers confirm; suspect marker removed |
| Learn | Blameless review; track data downtime (time to detect plus time to resolve) and recurrence |

Severity guide:
- Sev 1: incorrect data reached customers, invoices, regulators or automated decisions.
- Sev 2: critical internal dataset wrong or missing beyond SLA.
- Sev 3: non-critical dataset degraded, workaround exists.

## 7. Catalogue contract validation and synthetic data checks

Catalogue entries (grain, keys, relationships with confidence, privacy classification) are defined in `data-engineering` ([catalog-contracts-and-access-preflight.md](../../data-engineering/references/catalog-contracts-and-access-preflight.md)). Quality checks that use them:

- **Relationship tests:** for every relationship marked confirmed, test referential integrity and the stated cardinality on each load; for inferred ones, measure the match rate and alert below an agreed threshold; relationships marked assumed are not used for production joins until confirmed.
- **Grain tests:** uniqueness of the declared key at the declared grain.
- **Catalogue drift:** fail CI when a schema change removes or retypes a column the catalogue or a contract depends on.
- **Synthetic data fidelity:** compare the synthetic set with the source on the agreed marginal distributions, correlations and business rules; record the metrics and thresholds.
- **Synthetic data disclosure:** check that no synthetic record duplicates or nearly duplicates a real one (for example nearest-neighbour distance against a holdout baseline), and that rare attribute combinations cannot single out real people; privacy review signs off when the source includes personal data.
- Keep validation (contract pass or fail) and drift (distribution change) as separate checks with separate alerts.
