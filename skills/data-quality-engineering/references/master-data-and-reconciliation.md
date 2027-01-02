# Master data and table reconciliation

Use when designing master data management (customers, suppliers, products, employees, locations), entity matching and merging, reference data, or row-level comparison of tables after a migration or replication.

## 1. Hub style selection
| Style | Golden record lives | Source systems | Suits | Trade-offs |
|---|---|---|---|---|
| Registry | Not stored; an index links source records and computes a view on read | Remain authoritative and unchanged | Fast start, read-only analytics, many systems that cannot change | No cleansed data written back; view quality limited by sources |
| Consolidation | Hub, built in batch from sources | Unchanged; hub feeds reporting | Analytics and reporting single view | Operational systems keep their errors; latency of batch |
| Coexistence | Hub and sources; hub publishes back | Updated from hub but can still author | Gradual move to shared master data | Two-way sync conflicts need clear ownership rules per attribute |
| Centralised (transactional hub) | Hub is the system of entry | Consume from hub only | Strong governance, new or simplified landscapes | Highest change effort; hub availability becomes critical |

Choose by who must author records, how fresh the consumers need them, how far source systems can change, and the governance maturity available. Many programmes start with registry or consolidation and move towards coexistence.

## 2. Matching
1. **Standardise** before comparing: case, whitespace, punctuation, transliteration, address parsing, phone and identifier formats, known nickname and abbreviation tables.
2. **Block** to limit comparisons: only compare pairs sharing a blocking key (for example postcode plus first letter of surname). Use several blocking rules so a typo in one field does not hide a true match, and measure how many true matches each rule recovers.
3. **Compare** fields with suitable measures (exact, edit distance, Jaro-Winkler, numeric or date tolerance) at graded levels (exact, close, different, missing).
4. **Score**: in the probabilistic approach each comparison level has an m-probability (the chance of seeing it among true matches) and a u-probability (among non-matches); the weight is log2(m/u), and pair weights add up. Missing values contribute no evidence rather than evidence against.
5. **Thresholds**: set two. Above the upper threshold link automatically; below the lower threshold treat as distinct; in between send to a data steward for review. Set them from a labelled sample to meet target precision and recall, and size the review band to steward capacity.
6. **Cluster**: form entities from linked pairs and check for chaining (A matches B, B matches C, but A clearly is not C); cap or review large clusters.
7. **Measure**: keep a labelled evaluation set; report precision, recall and review volume at the chosen thresholds; re-measure when sources or rules change.

## 3. Survivorship
Decide per attribute, not per record, which value the golden record takes:

| Rule | Example use |
|---|---|
| Source priority (trust ranking per attribute) | Legal name from the company registry over CRM |
| Most recent, with a valid timestamp | Phone number, email |
| Most complete or validated | Address that passed validation |
| Most frequent across sources | Classification codes |
| Aggregate | Union of unique identifiers, all known addresses kept as history |

Keep lineage: for every golden attribute, store the source record, rule applied and time. Stewards may override a value, recorded with reason and expiry.

## 4. Merge, unmerge and stewardship
- Never delete the losing records; keep them linked to the surviving entity with the merge event, rule or steward, and time.
- **Should:** Make every merge reversible: unmerge restores the source records, recomputes golden values from the remaining members and republishes the change to subscribing systems, including any transactions re-pointed during the merge.
- Publish merge and unmerge events with old and new identifiers so downstream systems can update references.
- Steward workflow: queue items (review-band matches, survivorship conflicts, unmerge requests, data-quality exceptions) with priority and service level; record each decision and reason; feed decisions back into rule tuning; report queue age and decision reversal rate.
- Restrict merge, unmerge and override rights by domain, and log them.

## 5. Reference data and cross-system keys
- Manage code lists (countries, currencies, units, status codes, internal classifications) with an owner, versions, effective dates and deprecation rather than deletion; use published standards where they exist.
- Maintain cross-reference (crosswalk) tables that map each system's key to the master identifier and each local code to the reference value, with validity periods.
- Master identifiers are never reused and carry no meaning; source keys are stored with their system of origin.
- Distribute changes by event or scheduled publication with version numbers; consumers reject unknown codes to a quarantine rather than silently mapping them.

## 6. Keyed table reconciliation
Use to prove that a target table matches its source after migration, replication or transformation.

1. **Schema drift check**: compare column names, order-independent sets, types, lengths, precision, scale, nullability, collation and keys from the system catalogues. Report missing, extra and changed columns before comparing data; decide per difference whether it is expected.
2. **Counts**: compare row counts overall and per partition or business date.
3. **Hash pre-check for large tables**: compute a hash per row over normalised column values in a fixed column order, then aggregate hashes per key range or partition on both sides. Compare only the ranges whose aggregates differ at row level. Use a collision-resistant hash and the same normalisation on both sides; differences in aggregates prove a difference, equal aggregates are strong but not absolute evidence.
4. **Normalise types** before comparing: trim or preserve trailing spaces consistently, apply one collation or case rule, round decimals to the target scale, convert timestamps to one time zone and precision, represent booleans and empty strings consistently, and encode text in one character set. Record every normalisation rule in the report.
5. **Keyed row comparison**: full outer join on the business or primary key and classify each key as missing in target, extra in target, or present in both with differing columns. Compare columns with null-safe equality (in SQL, `IS DISTINCT FROM` or an equivalent expression), because ordinary `=` returns unknown when either side is null and silently hides differences.
6. **Duplicates**: check key uniqueness on both sides first; duplicate keys make the join misleading.

### Per-table report
| Field | Content |
|---|---|
| Table and key | Source and target names, key columns |
| Schema result | Pass or list of differences with expected or unexpected |
| Counts | Source, target, difference |
| Hash ranges | Ranges compared, ranges differing |
| Row results | Missing, extra, differing rows; top columns by difference count; sample keys |
| Normalisation rules | As applied |
| Verdict | Pass only when schema differences are all expected and there are zero unexplained row differences; otherwise fail with owner and action |
