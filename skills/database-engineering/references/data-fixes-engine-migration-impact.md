# Data fixes, engine migrations and impact analysis

Procedures for three risky database activities: ad hoc data corrections, moving between database engines, and tracing what depends on an object before changing it.

## 1. Data-fix discipline

1. **State rollback first.** Before writing the fix, record how the change will be undone: a backup or snapshot reference, an archive table of affected rows, or a reverse script. Confirm the backup is restorable.
2. **Dry run by default.** The script runs in preview mode unless an explicit flag is set; preview prints the predicate, the rows that would change (or a count and sample) and the expected after-state.
3. **Selective predicates.** Filter on keys or narrow, indexed conditions; never an unbounded `UPDATE` or `DELETE`. Record the expected row count from analysis before running.
4. **Explicit transaction and row-count assertion.** Begin a transaction, apply the change, compare the affected row count with the expected count and roll back automatically if it differs; commit only when it matches.
5. **Archive before delete.** Copy affected rows (with keys and a timestamp) to an archive table or file before deleting or overwriting.
6. **Batch large changes.** Capture the target keys first, then process them in bounded batches with a commit per batch, a pause to let replication and vacuum keep up, and progress logging so the job can resume.
7. **Run under approval** in production, with a second person reviewing the script and preview output.
8. **Record evidence:** script version, preview output, actual counts, start and end time, who ran it and where the archive is. Keep the rollback path until the owner confirms the fix.

```sql
-- PostgreSQL shape; adapt syntax for other engines
BEGIN;
CREATE TABLE fix_2027_01_orders_archive AS
  SELECT * FROM orders WHERE status = 'stuck' AND updated_at < '2026-12-01';
UPDATE orders SET status = 'cancelled'
  WHERE status = 'stuck' AND updated_at < '2026-12-01';
-- The client checks the reported row count against the expected 42 and issues ROLLBACK if different
COMMIT;
```

## 2. Cross-engine migration: semantic-difference screening

Moving SQL and data-access code between engines (for example Oracle to PostgreSQL, SQL Server to PostgreSQL, MySQL to another engine) changes behaviour in ways syntax converters do not catch. Screen every object and query against this list; each difference that applies needs at least one test.

| Area | What to check |
|---|---|
| Empty string and NULL | Whether a zero-length string is stored as NULL; comparisons, concatenation and uniqueness that depend on it |
| NULL ordering and comparison | Default position of NULLs in sorts; functions that treat NULLs as equal |
| Collation and sort order | Case and accent sensitivity; ordering of mixed-case and non-ASCII text; index use |
| Implicit casts | String-to-number and string-to-date conversions that one engine performs silently and the other rejects |
| Numeric types and rounding | Precision, scale, integer division, rounding mode |
| Date and time | Date with or without time part, time zones, default precision, date arithmetic |
| Sequences and identity | Caching, gaps, how values are fetched and reset |
| Transactions | DDL inside transactions, autocommit defaults, behaviour after an error within a transaction, isolation defaults |
| Procedural code | Language differences, exception handling, packages and global state, cursor behaviour |
| Views and materialised views | Refresh mechanism and timing |
| Identifiers | Case folding of unquoted names, reserved words, length limits |
| Pagination and limits | Row-limiting syntax and ordering guarantees |

### Worked example: Oracle to PostgreSQL

- Oracle treats a zero-length character value as NULL; PostgreSQL does not. `WHERE col = ''` finds rows in PostgreSQL that Oracle would store as NULL. Test: insert `''`, query with `IS NULL` and `= ''` on both engines.
- Oracle `DECODE` treats two nulls as equal; a `CASE` rewrite in PostgreSQL must use `IS NOT DISTINCT FROM` to keep that behaviour.
- PL/SQL resolves an ambiguous name as a column; PL/pgSQL raises an error unless `plpgsql.variable_conflict` is set. Test each function with a parameter named like a column.
- Oracle `VARCHAR2` maps to `varchar` or `text`; `NUMBER` to `numeric` (or a smaller type where range allows). Check that range and scale are preserved.
- Packages become schemas; package-level variables have no direct equivalent and need a session-state design.
- `FOR ... IN REVERSE` loop bounds are written in the opposite order in PL/pgSQL.
- Function bodies are string literals in PostgreSQL; use dollar quoting.

**Should:** keep a screening log with one row per object: differences found, test name, result on the source engine, result on the target engine.

### Parity oracle

Use the source engine as the oracle: run the existing integration tests, or captured representative queries with fixed data, against both engines and compare results (rows, order where ordering is specified, types, error behaviour). Port the data-access layer side by side so both versions can run against the same test data. A difference is either a bug to fix or an accepted change recorded with its owner.

### Human-applied DDL

Generated or converted DDL is reviewed and applied by a named human through the normal migration process, with a tested rollback (or restore point) for each step. Agents and converters propose scripts; they do not run them against shared environments.

## 3. Pre-change dependency trace

Before altering or dropping a table, column, view, function or procedure, trace what depends on it.

1. **Catalogue dependencies.** Query the engine's dependency views. Know their blind spots: PostgreSQL tracks dependencies of functions with string-literal bodies only for argument and result types, not for objects used in the body (SQL-standard `BEGIN ATOMIC` bodies are tracked); SQL Server's `sys.sql_expression_dependencies` records only by-name references in persisted object definitions, resolves some references only at run time, and does not track temporary tables or some system objects.
2. **Search object source text** for the name in all functions, procedures, triggers, views and policies, including dynamic SQL built from strings (dependency views do not see references assembled at run time; this is an inference from how they work, so search explicitly).
3. **Scheduled and external jobs:** job schedulers, ETL and reporting tools, replication and CDC configurations, exports.
4. **Application code and configuration:** ORM mappings, raw SQL, migrations, reports, dashboards, other repositories and services that connect to the database.
5. **Runtime evidence** where available: query statistics or logs over a representative period.
6. **Label each finding.**

| Label | Meaning |
|---|---|
| Direct | The object is referenced by name in a definition or code path that was read |
| Indirect | The dependency passes through another object (a view over a view, a function called by a job) |
| Uncertain | A possible match (dynamic SQL, similar names, unreadable code) that was not confirmed |

7. **State search limits:** the databases, schemas, repositories, revisions, tools and patterns searched, the time window of runtime evidence, and what could not be searched. "No dependencies found" is valid only within those limits.
