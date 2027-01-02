# Row-level security

Pitfalls and a test method for PostgreSQL row-level security (RLS), used to enforce per-tenant or per-user access inside the database.

## 1. Behaviour to know

- Enabling RLS on a table with no policies denies all rows to roles subject to RLS (default deny).
- Table owners, superusers and roles with `BYPASSRLS` bypass RLS. Use `ALTER TABLE ... FORCE ROW LEVEL SECURITY` to apply policies to the owner too, and never connect the application as the table owner or a superuser.
- Permissive policies for the same command combine with OR; restrictive policies combine with AND and narrow what permissive policies allow.
- A policy with `USING` and no `WITH CHECK` uses the same expression for new rows on `INSERT`/`UPDATE` where a check applies. Write `WITH CHECK` explicitly when the rule for writing differs from the rule for reading.
- `TRUNCATE` and foreign-key `REFERENCES` checks are not subject to RLS.
- Views run with the view owner's privileges and policies by default, so a view owned by a privileged role can expose rows the caller could not read. Create views with `security_invoker = true` where callers' policies must apply.
- `SECURITY DEFINER` functions run as their owner; a definer function owned by a bypassing role can read or write any row. Keep them few, set a fixed `search_path`, and check tenancy inside the function.

## 2. Policy design rules

1. **Bind ownership on write.** `WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid)` (or the equivalent for user ID) so a caller cannot insert or move a row into another tenant. A read-only `USING` clause does not stop this on its own if the write rule differs.
2. **Scope policies to roles** with `TO role_name` rather than `PUBLIC`, and to specific commands (`FOR SELECT`, `FOR UPDATE`) where rules differ.
3. **Set the identity safely.** The application sets the tenant or user identity per transaction (for example `SET LOCAL`) from an authenticated session, never from client input directly; connection pools must not leak a previous session's setting.
4. **Index policy columns.** The policy predicate is added to every query; index the tenant or owner column (usually as the leading column of composite indexes) and check plans with `EXPLAIN`.
5. **Keep policy expressions simple** and avoid subqueries to tables whose own policies might recurse or leak.

## 3. Proving policies work

1. **Two-principal negative tests.** Create two tenants (or users) A and B with data. As A, assert that B's rows are invisible to `SELECT`, and that `UPDATE`, `DELETE` and `INSERT` targeting B's rows or setting B's tenant ID fail or affect zero rows. Repeat as B.
2. **Test through every path:** tables, views, functions and the application's actual role, not as the owner.
3. **Mutation check.** Temporarily weaken a policy (drop the `WITH CHECK`, change the predicate to `true`) in a test database and confirm the negative tests fail. Tests that still pass do not test the policy.
4. **Regression gate:** run the tests in CI against a database built from migrations, and list tables with RLS disabled or no policies as a reviewed report.

**Must:** run RLS tests as a role that is subject to the policies (not a superuser, the table owner without `FORCE ROW LEVEL SECURITY`, or a `BYPASSRLS` role); those roles bypass RLS and make tests pass regardless of policy.
