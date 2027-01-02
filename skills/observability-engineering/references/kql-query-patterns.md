# KQL query patterns

Load this reference when writing or reviewing Kusto Query Language (KQL) queries for Azure Data Explorer, Azure Monitor Logs (Log Analytics), Microsoft Sentinel or Microsoft Fabric Real-Time Intelligence. Facts were checked against Microsoft Learn KQL documentation in January 2027; behaviour and limits can differ by service and change over time, so confirm against the current documentation for the target service. Telemetry design is in [telemetry-design.md](telemetry-design.md); SQL equivalents of analytical patterns are in `data-analytics`.

## 1. Query shape

Write queries as a pipeline from the narrowest data to the result:

```kusto
AppRequests
| where TimeGenerated between (datetime(2026-12-01) .. datetime(2026-12-08))
| where AppRoleName == "checkout-api"
| project TimeGenerated, OperationName, ResultCode, DurationMs
| summarize requests = count(), p95 = percentile(DurationMs, 95) by OperationName, bin(TimeGenerated, 1h)
| order by OperationName asc, TimeGenerated asc
```

- Filter on time first, then on the most selective columns, before any `extend`, `parse` or `join`.
- `project` only the columns needed as early as possible.
- Use `take` for a quick sample while exploring and `top` (which sorts) when order matters. Remove exploratory `take` before drawing conclusions.
- Use `let` to name time ranges and subqueries so each value is defined once.

## 2. Types and dynamic values

- Fields extracted from JSON (`parse_json`, `Properties.x`, `customDimensions.x`) are `dynamic`. Cast them explicitly with `tostring()`, `tolong()`, `todouble()`, `todatetime()` or `tobool()` before using them in `summarize ... by`, `join ... on`, `order by` or comparisons; grouping or joining on a dynamic value fails or behaves unexpectedly.
- Check for nulls after casting; a failed cast returns null, which silently drops rows from equality filters.
- Use `isempty()` and `isnotempty()` for strings, `isnull()` and `isnotnull()` for other types.

## 3. Time

- `datetime` values are always UTC. Convert for display only, with `datetime_utc_to_local()`, and state the time zone in the output.
- Write datetime literals in full ISO 8601 form, for example `datetime(2026-12-01T00:00:00Z)`.
- `ago(7d)` is relative to query start time; for reproducible analysis, use fixed `between` ranges and record them.
- `bin(TimeGenerated, 1h)` buckets time; buckets with no rows do not appear. Use `make-series` when missing buckets must appear as zero.

## 4. String operators

| Need | Operator | Notes |
| --- | --- | --- |
| Whole-term match (indexed, fast) | `has`, `has_any`, `has_all`, `hasprefix` | Terms are runs of alphanumeric characters; the term index covers terms of three or more characters. `"KustoExplorerQueryRun" has "Explorer"` is false |
| Substring match | `contains` | Scans values; slower on large tables |
| Exact match, case-sensitive | `==` | |
| Exact match, case-insensitive | `=~` | |
| Set membership | `in`, `in~` | `in` is case-sensitive; `in~` is not |

Prefer `has` when searching for a whole word or identifier; use `contains` only when a true substring match is required. Use the `_cs` variants when case matters.

- `extract(regex, group, text)` returns one capture group; `extract_all(regex, text)` requires the regular expression to contain between one and 16 capture groups and returns a dynamic array of matches, or null when nothing matches.
- `parse` is often simpler and faster than regular expressions for fixed-format log lines.

## 5. Joins

- `join` matches on equality only. For range or inequality conditions, join on a shared key and filter afterwards, or pre-bin time ranges.
- The default flavour is `innerunique`, which deduplicates the left side on the join key before matching. This differs from SQL's inner join and can silently drop rows. Always write the flavour explicitly: `join kind=inner`, `kind=leftouter`, `kind=leftanti` and so on.
- Check key cardinality before joining (`summarize count() by key | where count_ > 1` on each side) to avoid unexpected fan-out.
- Put the smaller table on the left where one side is consistently smaller.
- For enriching with a small reference table, `lookup` is often clearer than `join`.

## 6. Window-style calculations

Functions that depend on row order, such as `row_number()`, `prev()`, `next()` and `row_cumsum()`, only work on a serialized row set. Serialize by sorting (`order by`, `top`) or with `serialize`; `serialize` alone freezes an arbitrary order, so sort when order carries meaning. Serialization can prevent parallel execution; apply it to the smallest row set possible, after filtering and aggregation.

```kusto
DailyTotals
| order by Day asc
| extend running_total = row_cumsum(Total), previous = prev(Total)
```

## 7. Result limits

By default, Kusto returns at most 500,000 records or 64 MB to the client; exceeding either fails with a partial query failure (`E_QUERY_RESULT_SET_TOO_LARGE`). Fix by aggregating in the query, projecting fewer columns, or using data export for bulk extraction. `set notruncation;` removes the limit, but Microsoft recommends keeping some limit; do not use it to pull bulk data into a client for aggregation that the query could do. Memory-heavy `join`, `summarize` and `make-series` can fail with `E_RUNAWAY_QUERY`; reduce data earlier or use shuffle strategies.

## 8. Error recovery

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| Join or summarize fails on a dynamic column | Key is `dynamic` | Cast with `tostring()` or `tolong()` |
| Fewer rows than expected after join | Default `innerunique` deduplicated the left side | Specify `kind=inner` or the intended flavour |
| More rows than expected after join | Duplicate keys on both sides | Check cardinality; deduplicate or aggregate first |
| `has` misses a value that is visible | Search term is only part of a larger term (for example `has "Explorer"` against `KustoExplorerQueryRun`) | Use `contains`, or search for the whole term |
| `prev()` or `row_cumsum()` error | Row set not serialized | `order by` or `serialize` before the calculation |
| Partial query failure on result size | Result above 500,000 records or 64 MB | Aggregate, project, or export |
| Empty time buckets missing from chart | `bin` omits empty buckets | Use `make-series` with a default of 0 |
| Results shift across days | Local time assumed | Convert consistently from UTC |

## 9. Review checklist

- Time range is explicit and recorded; time zone stated in outputs.
- Every join states its kind; key cardinality checked.
- Dynamic fields cast before grouping, joining or sorting.
- `has` versus `contains` chosen deliberately; case sensitivity intended.
- No exploratory `take` left in a query used for conclusions.
- Result size within limits without `notruncation`, or export used instead.
