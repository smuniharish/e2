# SQL Analytical Patterns

Patterns for the questions analysts answer every week. Each Python block below was executed with Python 3.14 and its built-in SQLite 3.50 driver; the SQL uses standard window-function syntax that also runs on PostgreSQL with at most minor changes (noted). Always check row counts and grain before and after each step.

## 1. Know the grain first

Before writing any aggregate, state the grain of each table ("one row per order line", "one row per user per day"). Most wrong numbers come from joining tables of different grain and then summing, which multiplies rows (fan-out). Check:

```sql
SELECT COUNT(*) AS n_rows, COUNT(DISTINCT order_id) AS n_orders FROM order_lines;
-- after a join, the count of the driving key should not change unexpectedly
```

## 2. Window functions

Window functions compute across related rows without collapsing them. Core forms:
- ROW_NUMBER, RANK, DENSE_RANK for ordering within partitions.
- LAG and LEAD to compare with previous or next rows.
- SUM, AVG, COUNT with OVER (PARTITION BY ... ORDER BY ... ROWS BETWEEN ...) for running totals and moving averages.
- Specify the frame explicitly for moving windows; the default frame with ORDER BY is "range from the start to the current row", which treats ties as one peer group.

```python
import sqlite3
con = sqlite3.connect(":memory:")
con.executescript("""
CREATE TABLE events(user_id INT, ts TEXT, kind TEXT, amount REAL);
INSERT INTO events VALUES
 (1,'2026-01-03','signup',NULL),(1,'2026-01-03','signup',NULL),
 (1,'2026-01-05','purchase',20),(1,'2026-02-10','purchase',35),
 (2,'2026-01-20','signup',NULL),(2,'2026-03-02','purchase',50),
 (3,'2026-02-01','signup',NULL),(3,'2026-02-02','purchase',10),
 (3,'2026-02-03','purchase',15),(3,'2026-02-04','purchase',5),
 (3,'2026-02-07','purchase',8),(4,'2026-02-15','signup',NULL);
""")

# Deduplicate exact repeats, keeping one row per (user, ts, kind)
dedup = con.execute("""
WITH ranked AS (
  SELECT *, ROW_NUMBER() OVER (PARTITION BY user_id, ts, kind ORDER BY ts) AS rn
  FROM events)
SELECT COUNT(*) FROM ranked WHERE rn = 1""").fetchone()[0]
print("rows after dedup:", dedup)                       # 11 of 12

# Running total and previous purchase gap per user
for row in con.execute("""
SELECT user_id, ts, amount,
       SUM(amount) OVER (PARTITION BY user_id ORDER BY ts
                         ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) AS running,
       julianday(ts) - julianday(LAG(ts) OVER (PARTITION BY user_id ORDER BY ts)) AS gap_days
FROM events WHERE kind = 'purchase' ORDER BY user_id, ts"""):
    print(row)
```
On PostgreSQL replace julianday differences with date subtraction (ts::date - LAG(ts)::date).

Observed: 11 rows after deduplication; user 1 running totals 20 then 55 with a 36-day gap; user 3 running totals 10, 25, 30, 38 with gaps 1, 1, 3 days.

## 3. Gaps and islands (streaks, sessions)

Consecutive runs can be found by subtracting a row number from the sequence value: rows in the same run share the difference.

```python
import sqlite3
con = sqlite3.connect(":memory:")
con.executescript("""
CREATE TABLE active(user_id INT, day TEXT);
INSERT INTO active VALUES (7,'2026-02-01'),(7,'2026-02-02'),(7,'2026-02-03'),
 (7,'2026-02-05'),(7,'2026-02-06'),(7,'2026-02-09');
""")
rows = con.execute("""
WITH numbered AS (
  SELECT user_id, day,
         julianday(day) - ROW_NUMBER() OVER (PARTITION BY user_id ORDER BY day) AS grp
  FROM active)
SELECT user_id, MIN(day) AS start_day, MAX(day) AS end_day, COUNT(*) AS length
FROM numbered GROUP BY user_id, grp ORDER BY start_day""").fetchall()
print(rows)
assert [r[3] for r in rows] == [3, 2, 1]
```
Observed: three streaks of 3, 2 and 1 days. For sessionisation by inactivity (new session after 30 minutes idle), flag rows where the LAG gap exceeds the threshold, then take a running SUM of the flag as the session number.

## 4. Cohort retention

Define the cohort (first activity month), the activity event, and the period index. Divide by the cohort size, not by the number of users active in the period.

```python
import sqlite3
con = sqlite3.connect(":memory:")
con.executescript("""
CREATE TABLE activity(user_id INT, day TEXT);
INSERT INTO activity VALUES
 (1,'2026-01-03'),(1,'2026-02-11'),(1,'2026-03-09'),
 (2,'2026-01-20'),(2,'2026-03-02'),
 (3,'2026-01-28'),
 (4,'2026-02-01'),(4,'2026-02-20'),(4,'2026-03-15'),
 (5,'2026-02-15');
""")
rows = con.execute("""
WITH firsts AS (
  SELECT user_id, MIN(strftime('%Y-%m', day)) AS cohort FROM activity GROUP BY user_id),
periods AS (
  SELECT DISTINCT a.user_id, f.cohort,
    (CAST(strftime('%Y', a.day) AS INT) * 12 + CAST(strftime('%m', a.day) AS INT))
  - (CAST(substr(f.cohort, 1, 4) AS INT) * 12 + CAST(substr(f.cohort, 6, 2) AS INT)) AS period
  FROM activity a JOIN firsts f USING (user_id)),
sizes AS (SELECT cohort, COUNT(*) AS n FROM firsts GROUP BY cohort)
SELECT p.cohort, p.period, COUNT(*) AS users, s.n AS cohort_size,
       ROUND(1.0 * COUNT(*) / s.n, 3) AS retention
FROM periods p JOIN sizes s USING (cohort)
GROUP BY p.cohort, p.period ORDER BY p.cohort, p.period""").fetchall()
for r in rows:
    print(r)
```
Observed: the 2026-01 cohort (3 users) retains 1/3 in month 1 and 2/3 in month 2; the 2026-02 cohort (2 users) retains 1/2 in month 1. Note retention can rise between periods when users return; decide whether you mean "active in period k" or "still active through period k" (unbounded vs bounded retention) and label it. Recent cohorts have not had time to reach later periods: leave those cells empty, never zero.

## 5. Funnels

Count users reaching each step in order, within a time window, and report both step-to-step and top-of-funnel conversion.

```python
import sqlite3
con = sqlite3.connect(":memory:")
con.executescript("""
CREATE TABLE ev(user_id INT, ts TEXT, step TEXT);
INSERT INTO ev VALUES
 (1,'2026-03-01 10:00','view'),(1,'2026-03-01 10:02','cart'),(1,'2026-03-01 10:05','pay'),
 (2,'2026-03-01 11:00','view'),(2,'2026-03-01 11:03','cart'),
 (3,'2026-03-01 12:00','view'),
 (4,'2026-03-01 09:00','cart'),(4,'2026-03-01 09:10','view'),
 (5,'2026-03-01 08:00','view'),(5,'2026-03-03 08:00','cart'),(5,'2026-03-03 08:01','pay');
""")
row = con.execute("""
WITH v AS (SELECT user_id, MIN(ts) AS t FROM ev WHERE step='view' GROUP BY user_id),
c AS (SELECT v.user_id, MIN(e.ts) AS t FROM v JOIN ev e ON e.user_id=v.user_id
      AND e.step='cart' AND e.ts >= v.t AND julianday(e.ts) - julianday(v.t) <= 1
      GROUP BY v.user_id),
p AS (SELECT c.user_id FROM c JOIN ev e ON e.user_id=c.user_id
      AND e.step='pay' AND e.ts >= c.t AND julianday(e.ts) - julianday(c.t) <= 1
      GROUP BY c.user_id)
SELECT (SELECT COUNT(*) FROM v), (SELECT COUNT(*) FROM c), (SELECT COUNT(*) FROM p)""").fetchone()
print(row)
assert row == (5, 2, 1)
```
Observed (5, 2, 1): user 4 added to cart before viewing (out of order) and user 5 converted outside the one-day window, so neither counts as a funnel conversion. State the ordering and window rules with every funnel; changing them changes the answer.

## 6. Other recurring patterns

- **Top N per group:** ROW_NUMBER() OVER (PARTITION BY group ORDER BY metric DESC) and filter rn <= N; decide how to break ties.
- **Latest record per key (slowly changing data):** ROW_NUMBER ordered by updated_at DESC, filter rn = 1; ensure updated_at is unique per key or add a tie-breaker.
- **Percent of total:** value / SUM(value) OVER (PARTITION BY group).
- **Moving average:** AVG(x) OVER (ORDER BY day ROWS BETWEEN 6 PRECEDING AND CURRENT ROW); fill missing days from a calendar table first, otherwise "7 rows" is not "7 days".
- **Medians and percentiles:** PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY x) on PostgreSQL; SQLite needs a window-based workaround or computation outside SQL.
- **Distinct counts across periods:** never sum daily distinct users to get monthly distinct users; count distinct over the month.
- **Anti-joins:** NOT EXISTS is safer than NOT IN when the subquery can return NULL.

## 7. Defensive checks to run with every analysis

- Row counts at each CTE; unexpected growth means fan-out.
- Null rates of key columns, and how NULLs are treated (COUNT(col) skips them; AVG ignores them; comparisons with NULL are unknown).
- Duplicate keys at the stated grain.
- Date boundaries and time zones (event time vs load time; UTC vs local); off-by-one at period edges.
- Reconciliation to a trusted total (finance figure, source-system count) within a stated tolerance.
- Test and internal accounts, bots and refunds excluded or included deliberately.

## 8. KQL differences for analysts

When the data lives in Azure Data Explorer, Azure Monitor Logs, Microsoft Sentinel or Fabric Real-Time Intelligence, the same patterns apply in Kusto Query Language with differences that change results. Details and an error table are in `observability-engineering` ([kql-query-patterns.md](../../observability-engineering/references/kql-query-patterns.md)).

| SQL habit | KQL behaviour | Do this |
| --- | --- | --- |
| `JOIN` means inner join | Default `join` flavour is `innerunique`, which deduplicates the left side on the key | Always write `kind=inner`, `kind=leftouter` and so on |
| Join on any condition | Equality only | Join on keys, then filter ranges |
| `LIKE '%x%'` | `contains` scans; `has` matches whole indexed terms | Use `has` for whole words, `contains` only for substrings |
| Window functions with `OVER (ORDER BY ...)` | `prev()`, `next()`, `row_cumsum()` need a serialized (sorted) row set | `order by` before the calculation |
| Group by a JSON field | JSON fields are `dynamic` | Cast with `tostring()` or `tolong()` first |
| `GROUP BY` date truncation shows all periods | `bin()` omits empty buckets | Use `make-series` when zeros must appear |
| Local time columns | `datetime` is always UTC | Convert only for display and state the time zone |

Freshness: SQL dialect notes reflect current PostgreSQL and SQLite releases; last reviewed 2026-12.
