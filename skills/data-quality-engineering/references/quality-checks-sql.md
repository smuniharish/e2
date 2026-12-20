# Quality Checks in SQL

SQL below uses PostgreSQL-style date arithmetic; adapt functions such as `CURRENT_DATE - 7`, `extract(dow ...)` and `stddev_samp` to your engine.

## 1. Check catalogue by dimension

| Dimension | Check | Typical severity |
|---|---|---|
| Completeness | Required column null rate equals 0 or stays below threshold | Blocking for keys, warning for optional attributes |
| Completeness | Expected partitions or hours present | Blocking for scheduled publishes |
| Completeness | Row count within expected band versus source or history | Blocking for critical datasets |
| Validity | Type parse success, range, enumeration, regex format (email shape, ISO country) | Row-level quarantine |
| Validity | Units and scale (cents vs currency units, milliseconds vs seconds) | Blocking; usually caught by range checks |
| Uniqueness | Primary or natural key unique per grain | Blocking |
| Uniqueness | Event id unique within dedup window | Row-level dedup plus warning on rate |
| Timeliness | `max(loaded_at)` within SLA; event-to-load lag percentile | Alert |
| Consistency | Foreign keys resolve; parent/child counts reconcile | Warning or blocking by threshold |
| Consistency | Cross-field rules (`shipped_at >= ordered_at`, `end >= start`) | Row-level quarantine |
| Consistency | Totals reconcile with system of record (ledger, source counts) | Blocking for finance |
| Accuracy | Golden records produce expected outputs; sampled manual audit | Alert and incident |

## 2. Reusable check queries
Each check returns violating rows or a single metric row; the runner fails when the result breaches the configured threshold.

Missing expected hourly partitions:
```sql
WITH expected AS (
  SELECT generate_series(date_trunc('day', now() - interval '1 day'),
                         date_trunc('day', now()) - interval '1 hour',
                         interval '1 hour') AS hour_start
)
SELECT e.hour_start
FROM expected e
LEFT JOIN (SELECT DISTINCT date_trunc('hour', event_time) AS hour_start FROM raw.clickstream
           WHERE event_time >= now() - interval '2 days') a USING (hour_start)
WHERE a.hour_start IS NULL;
```

Cross-field consistency:
```sql
SELECT order_id FROM staging.orders
WHERE shipped_at < ordered_at OR (status = 'shipped' AND shipped_at IS NULL);
```

Row conservation across a transformation (no fan-out from joins):
```sql
SELECT
  (SELECT count(*) FROM staging.orders WHERE load_date = DATE '2026-12-19') AS src_rows,
  (SELECT count(*) FROM marts.fct_orders WHERE order_date = DATE '2026-12-19') AS tgt_rows;
-- expect equality when the grain is one row per order
```

Reconciliation with the source system's daily control totals:
```sql
SELECT c.business_date, c.txn_count, c.amount_total,
       t.txn_count AS wh_count, t.amount_total AS wh_amount
FROM control.source_daily_totals c
LEFT JOIN (
  SELECT business_date, count(*) AS txn_count, sum(amount) AS amount_total
  FROM marts.fct_transactions GROUP BY business_date
) t USING (business_date)
WHERE c.business_date >= CURRENT_DATE - 7
  AND (t.txn_count IS DISTINCT FROM c.txn_count OR t.amount_total IS DISTINCT FROM c.amount_total);
```

## 3. Anomaly detection on volume and distribution

Same-weekday z-score on daily volume (eight-week history):
```sql
WITH daily AS (
  SELECT load_date, count(*) AS n
  FROM raw.orders
  WHERE load_date >= CURRENT_DATE - 64
  GROUP BY load_date
), scored AS (
  SELECT d.load_date, d.n,
         avg(h.n)         AS mean_n,
         stddev_samp(h.n) AS sd_n,
         count(h.n)       AS history_points
  FROM daily d
  JOIN daily h
    ON h.load_date < d.load_date
   AND h.load_date >= d.load_date - 56
   AND extract(dow FROM h.load_date) = extract(dow FROM d.load_date)
  GROUP BY d.load_date, d.n
)
SELECT load_date, n, mean_n, sd_n,
       (n - mean_n) / nullif(sd_n, 0) AS z
FROM scored
WHERE load_date = CURRENT_DATE - 1 AND history_points >= 4;
-- alert when |z| exceeds a threshold tuned on history (for example 3), or when n = 0
```
Notes:
- With few history points, prefer percent deviation from the same-weekday median; z-scores on four or eight points are unstable.
- Exclude known holidays and incident days from the baseline or model them explicitly.
- For heavy-tailed metrics, use median and median absolute deviation instead of mean and standard deviation.

Null-rate drift per column (store daily profile snapshots, then compare):
```sql
INSERT INTO dq.column_profile (dataset, column_name, profile_date, rows_total, nulls, distinct_values)
SELECT 'staging.payments', 'merchant_id', DATE '2026-12-19',
       count(*), count(*) - count(merchant_id), count(DISTINCT merchant_id)
FROM staging.payments WHERE load_date = DATE '2026-12-19';
```

Categorical distribution shift with the population stability index, comparing today's shares `a_i` with baseline shares `e_i`:

PSI = sum over categories of (a_i - e_i) * ln(a_i / e_i)

```sql
WITH base AS (
  SELECT country, count(*)::numeric / sum(count(*)) OVER () AS e
  FROM staging.payments WHERE load_date BETWEEN CURRENT_DATE - 29 AND CURRENT_DATE - 2
  GROUP BY country
), cur AS (
  SELECT country, count(*)::numeric / sum(count(*)) OVER () AS a
  FROM staging.payments WHERE load_date = CURRENT_DATE - 1
  GROUP BY country
)
SELECT sum((coalesce(c.a, 0.0001) - coalesce(b.e, 0.0001))
           * ln(coalesce(c.a, 0.0001) / coalesce(b.e, 0.0001))) AS psi
FROM base b FULL OUTER JOIN cur c USING (country);
```
The small floor avoids division by zero for new or vanished categories. Commonly quoted thresholds (around 0.1 for "investigate" and 0.25 for "significant") are heuristics; calibrate on your history.

## 4. Quarantine design

```sql
CREATE TABLE dq.quarantine (
  quarantine_id   bigserial PRIMARY KEY,
  dataset         text        NOT NULL,
  source_position text        NOT NULL,   -- file+line, topic/partition/offset, or source PK
  received_at     timestamptz NOT NULL DEFAULT now(),
  check_name      text        NOT NULL,
  reason_code     text        NOT NULL,
  payload         jsonb       NOT NULL,   -- original record; apply same classification as source
  contract_version text       NOT NULL,
  status          text        NOT NULL DEFAULT 'open'
                  CHECK (status IN ('open', 'replayed', 'discarded')),
  resolved_at     timestamptz
);
CREATE INDEX ON dq.quarantine (dataset, status, received_at);
```
Operating rules:
- Quarantine is never a silent sink: alert on rate (rejects per thousand rows) and on age of oldest open item.
- Replay through the same validation path after the fix; record the outcome in `status`.
- Discarding requires an owner decision and a recorded reason.
- Apply retention and access controls equal to or stricter than the source data.

## 5. Declarative tests in a transformation framework
Frameworks such as dbt express common checks declaratively. The shape below uses the `data_tests` key (dbt 1.8 and later) with test inputs nested under `arguments` (1.10.5 and later; older versions put `values`, `to` and `field` directly under the test name):
```yaml
models:
  - name: fct_orders
    columns:
      - name: order_id
        data_tests: [unique, not_null]
      - name: status
        data_tests:
          - accepted_values:
              arguments:
                values: ['placed', 'shipped', 'returned', 'cancelled']
              config:
                severity: error
      - name: customer_key
        data_tests:
          - relationships:
              arguments:
                to: ref('dim_customer')
                field: customer_key
```
`relationships` and `accepted_values` ignore `NULL`s, so pair them with `not_null` where a value is mandatory. Use custom SQL tests for reconciliation and cross-field rules, and set test severity (`error` versus `warn`) to match the contract. Freshness: check current dbt documentation for test syntax; last reviewed 2026-12.

## 6. Coverage report template
| Dataset | Completeness | Validity | Uniqueness | Timeliness | Consistency | Accuracy | Owner | Last incident |
|---|---|---|---|---|---|---|---|---|
| marts.fct_orders | keys, partitions | status enum, amount range | order_id | 2h SLA | FK to customer, ledger totals | golden accounts | orders-data team | (date and cause) |

Gaps in this table are the backlog for the next iteration.
