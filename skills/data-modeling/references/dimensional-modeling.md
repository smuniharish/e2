# Dimensional Modelling

SQL uses PostgreSQL-compatible syntax; adapt `UPDATE ... FROM`, sequences and hash functions to your warehouse (many support `MERGE`).

## 1. Four-step design
1. **Business process**: an operational activity that generates measurable events (order placement, shipment, claim payment).
2. **Grain**: one sentence, for example "one row per order line as placed" or "one row per account per calendar day". Choose the most atomic grain available; aggregates can be derived, detail cannot.
3. **Dimensions**: everything true at the grain that describes it (date, customer, product, store, promotion).
4. **Facts**: numeric measures true at the grain. A measure that belongs to a different grain (order-level shipping fee in a line-level fact) must be allocated or put in another fact.

## 2. Fact table types
| Type | Row means | Updated? | Example | Notes |
|---|---|---|---|---|
| Transaction | One event | Insert only | Payment captured | Most common; sparse |
| Periodic snapshot | State per period | Insert per period | Account balance per day | Dense; balances are semi-additive |
| Accumulating snapshot | One process instance | Updated as milestones occur | Order with placed, packed, shipped, delivered dates | Has several date keys and lag measures |
| Factless | Event or coverage without measures | Insert only | Student attended class; product on promotion | Count rows to answer questions |

## 3. Bus matrix
Rows are business processes (facts); columns are conformed dimensions. A mark means the fact uses that dimension. It drives incremental delivery and shows where conformance matters most.

| Process | Date | Customer | Product | Store | Promotion | Employee |
|---|---|---|---|---|---|---|
| Orders | X | X | X | X | X | |
| Shipments | X | X | X | X | | X |
| Returns | X | X | X | X | | |
| Inventory snapshot | X | | X | X | | |

## 4. Special dimension patterns
- **Date dimension**: one row per calendar day with fiscal attributes, holidays, week numbering; integer key like `20261219` is common. Add a separate time-of-day dimension if needed rather than a timestamp dimension.
- **Role-playing**: one physical dimension used under several roles (order date, ship date) via views or aliases.
- **Degenerate dimension**: transaction identifiers (order number) stored in the fact without a dimension table.
- **Junk dimension**: combines low-cardinality flags (payment type, gift-wrap flag) into one small dimension to avoid many tiny ones.
- **Mini-dimension**: rapidly changing attributes (age band, credit band) split from a large type 2 dimension, referenced directly from facts.
- **Bridge table**: many-to-many relationships (accounts with multiple holders, patients with multiple diagnoses) with optional weighting factors that sum to 1 to avoid double counting.
- **Unknown members**: reserved keys such as `-1` (unknown), `-2` (not applicable) loaded in every dimension so facts never drop rows.

## 5. Slowly changing dimension type 2 load
Dimension table with a change-detection hash:
```sql
CREATE SEQUENCE dim_customer_seq;
CREATE TABLE dim_customer (
  customer_key bigint PRIMARY KEY,
  customer_id  bigint      NOT NULL,     -- business key
  name         text, region text, segment text,
  attr_hash    text        NOT NULL,     -- hash of type 2 attributes
  valid_from   timestamp   NOT NULL,
  valid_to     timestamp   NOT NULL,     -- exclusive upper bound
  is_current   boolean     NOT NULL
);
CREATE UNIQUE INDEX dim_customer_one_current ON dim_customer (customer_id) WHERE is_current;
```

Staging must hold exactly one row per business key for the load, with the hash computed the same way every time (nulls normalised):
```sql
CREATE TABLE stg_customer AS
SELECT customer_id, name, region, segment, extracted_at,
       md5(concat_ws('|', coalesce(region, '~'), coalesce(segment, '~'))) AS attr_hash
FROM raw_customer_latest;
```
Here `name` is treated as type 1 (overwritten), `region` and `segment` as type 2.

Load in one transaction:
```sql
BEGIN;

-- type 1 attributes: overwrite on all versions (or current only, by policy)
UPDATE dim_customer d
SET name = s.name
FROM stg_customer s
WHERE d.customer_id = s.customer_id AND d.name IS DISTINCT FROM s.name;

-- type 2: close current versions whose tracked attributes changed
UPDATE dim_customer d
SET valid_to = s.extracted_at, is_current = false
FROM stg_customer s
WHERE d.customer_id = s.customer_id
  AND d.is_current
  AND d.attr_hash <> s.attr_hash;

-- insert new versions for new business keys and for keys closed above
INSERT INTO dim_customer (customer_key, customer_id, name, region, segment, attr_hash,
                          valid_from, valid_to, is_current)
SELECT nextval('dim_customer_seq'), s.customer_id, s.name, s.region, s.segment, s.attr_hash,
       s.extracted_at, TIMESTAMP '9999-12-31 00:00:00', true
FROM stg_customer s
LEFT JOIN dim_customer d ON d.customer_id = s.customer_id AND d.is_current
WHERE d.customer_id IS NULL;

COMMIT;
```
Rerunning with the same staging data changes nothing (idempotent). Deletions in the source need a policy: close the current row, or flag `is_deleted`.

Fact load picks the version valid at event time (half-open interval) and falls back to the unknown member:
```sql
INSERT INTO fct_order_line (order_id, line_no, date_key, customer_key, product_key,
                            quantity, net_amount, discount_amount)
SELECT o.order_id, o.line_no,
       CAST(to_char(o.ordered_at, 'YYYYMMDD') AS int),
       coalesce(c.customer_key, -1),
       coalesce(p.product_key, -1),
       o.quantity, o.net_amount, o.discount_amount
FROM stg_order_lines o
LEFT JOIN dim_customer c
  ON c.customer_id = o.customer_id
 AND o.ordered_at >= c.valid_from AND o.ordered_at < c.valid_to
LEFT JOIN dim_product p
  ON p.product_id = o.product_id AND p.is_current
ON CONFLICT (order_id, line_no) DO NOTHING;
```

Validation:
```sql
-- overlapping or gapped versions per business key
SELECT customer_id, valid_from, valid_to, next_from
FROM (
  SELECT customer_id, valid_from, valid_to,
         lead(valid_from) OVER (PARTITION BY customer_id ORDER BY valid_from) AS next_from
  FROM dim_customer
) v
WHERE next_from IS NOT NULL AND next_from <> valid_to;

-- exactly one current row per business key
SELECT customer_id FROM dim_customer GROUP BY customer_id
HAVING sum(CASE WHEN is_current THEN 1 ELSE 0 END) <> 1;
```

## 6. Late-arriving data
- **Late fact**: look up the dimension version valid at the fact's event time (the half-open join above handles it).
- **Late or early dimension** (fact references a customer not yet loaded): insert an inferred member with the business key and default "unknown" attributes, flagged `is_inferred`; when the real record arrives, update the inferred row in place (type 1) rather than versioning it.

## 7. Aggregation rules
| Measure | Additivity | Correct roll-up |
|---|---|---|
| Sales amount, quantity | Additive | Sum on any dimension |
| Account balance, inventory level | Semi-additive | Sum across accounts or products; across time use period-end or average |
| Unit price, margin percent, conversion rate | Non-additive | Recompute from stored components (revenue and cost; conversions and sessions) |
| Distinct customers | Non-additive | Count distinct at query time or use mergeable sketches with stated error |

## 8. Data vault overview
| Construct | Contains | Example |
|---|---|---|
| Hub | Unique business keys, load timestamp, record source | `hub_customer(customer_hk, customer_bk, load_ts, record_source)` |
| Link | Relationship between hubs | `link_order_customer(order_customer_hk, order_hk, customer_hk, load_ts, record_source)` |
| Satellite | Descriptive attributes over time for a hub or link | `sat_customer_crm(customer_hk, load_ts, hash_diff, name, region, record_source)` |

Characteristics: insert-only, auditable to the source record, parallel-loadable because hash keys are computed from business keys rather than looked up. Costs: many tables, complex queries, and a separate dimensional layer is still needed for consumers. Choose it when integrating many sources that change often and when audit trails of every source value are required.
