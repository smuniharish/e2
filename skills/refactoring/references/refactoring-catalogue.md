# Refactoring catalogue and legacy techniques

All mechanics assume: run the relevant tests after every numbered step, and commit when green. If a step turns tests red and the cause is not obvious within minutes, revert to the last green commit and take a smaller step.

## 1. Smells to refactorings
| Smell (prompt to investigate) | Typical refactorings |
|---|---|
| Long function | Extract function; replace temp with query; decompose conditional |
| Large class / module with several reasons to change | Extract class; move function; split module by responsibility |
| Duplicated code | Extract function; pull up method; form template function (only after the variation is clear) |
| Long parameter list | Introduce parameter object; preserve whole object; remove flag argument |
| Feature envy (function uses another object's data more than its own) | Move function |
| Data clumps (same fields travel together) | Extract class / value object |
| Primitive obsession (strings for money, IDs, units) | Replace primitive with value object |
| Switch on type repeated in several places | Replace conditional with polymorphism, or a lookup table |
| Shotgun surgery (one change touches many places) | Move function and field to gather the responsibility |
| Divergent change (one module changes for many reasons) | Split phase; extract class |
| Message chains (`a.b().c().d()`) | Hide delegate; move function closer to the data |
| Speculative generality | Collapse hierarchy; inline function or class; remove unused parameters |
| Mutable shared data | Encapsulate variable; replace with immutable value; separate query from modifier |
| Comments explaining confusing code | Rename; extract function named after the comment |

## 2. Mechanics of common refactorings

### Rename (variable, function, type)
1. If the symbol is public or used outside the repository, plan a parallel change: add the new name, delegate the old one to it, deprecate.
2. Otherwise use the IDE/language-server rename.
3. Search for string-based uses (reflection, config, templates, SQL, logs, metrics names, documentation) and update them deliberately.

### Extract function
1. Name the new function by intent ("what", not "how").
2. Copy the fragment; pass variables it reads as parameters; return values it modifies (if more than one, consider extracting a class or splitting further).
3. Replace the fragment with the call.
4. Look for other occurrences of the same fragment and replace them.

### Inline function
1. Check the function is not polymorphic (overridden) and not part of a public contract.
2. Replace each call with the body, adapting parameters.
3. Remove the function.

### Move function
1. Examine what the function uses in its current context; decide whether those should move too.
2. Copy to the target, adjust to its new context.
3. Make the old function delegate to the new one; test.
4. Redirect callers; remove the old function.

### Introduce parameter object
1. Create an immutable type for the grouped values.
2. Add it as a new parameter (keeping old ones); construct it at callers.
3. Move uses inside the function to read from the object; remove old parameters one at a time.
4. Look for behaviour that belongs on the new type.

### Replace conditional with polymorphism
1. Ensure the type distinctions exist as classes (or create them with a factory).
2. Move one branch at a time into an overriding method; the base method keeps the remaining branches.
3. When all branches are moved, make the base method abstract or default.

### Split phase
1. Identify two sequential concerns mixed in one function (for example parse then compute).
2. Extract the second phase into its own function taking an intermediate data structure.
3. Move first-phase results into that structure step by step until the phases communicate only through it.

### Separate query from modifier
1. Create a side-effect-free query returning the value.
2. Make callers call the query, then the modifier.
3. Remove the return value from the modifier.

## 3. Legacy code: getting under test
A **seam** is a place where behaviour can be changed without editing the code at that place. Choose the least invasive seam that lets a test substitute a dependency or observe an effect.

| Seam / technique | How | Use when |
|---|---|---|
| Parameterise function or constructor | Add a parameter with a default equal to the current dependency | Hard-wired dependency in a function or constructor |
| Extract interface | Define an interface for the dependency; depend on it | Statically typed code with concrete collaborator types |
| Subclass and override | Make the problematic call a protected method; override in a test subclass | Class you cannot easily restructure yet |
| Wrap method / wrap class | Put new behaviour in a new function that calls the old one | Adding behaviour to untested code without editing its body |
| Sprout method / class | Write new logic in a new, tested unit and call it from the legacy code | Adding a feature inside untested code |
| Link/module seam | Replace a module at import/link time in tests (for example dependency injection container, module patching) | Global or static dependencies |
| Introduce static setter / instance replacement | Allow tests to replace a singleton | Singletons; use sparingly and reset after tests |

Characterisation testing procedure:
1. Choose the boundary where outputs are observable (function return, file output, HTTP response).
2. Write a test calling it with a representative input and an obviously wrong expected value.
3. Run it; copy the actual output into the expectation. That is the current behaviour.
4. Add inputs for boundaries and branches until coverage of the area you will change is adequate (branch coverage tools help find gaps).
5. For complex outputs, use approved/golden files and review diffs carefully; normalise unstable values (timestamps, IDs).
6. Keep surprising behaviours pinned and listed; decide separately whether they are bugs.

## 4. Strangler fig
1. Identify an interception point in front of the legacy component (reverse proxy route, API gateway, message router, facade function).
2. Route all traffic through the facade unchanged; deploy; verify parity.
3. Choose a thin slice; implement it in the new component with tests derived from characterisation of the legacy behaviour.
4. Optionally run in comparison mode: send the request to both, return legacy result, log differences, fix until differences are explained.
5. Shift the slice gradually (percentage, tenant or feature flag), monitoring errors, latency and business metrics; keep a rollback switch.
6. When stable for the agreed period, delete the legacy path for that slice.
7. Repeat. Track remaining slices; reassess whether the tail is worth migrating.
Data ownership: decide per slice whether the new component reads legacy data, owns a migrated copy with synchronisation, or owns its data outright. Long-lived shared databases keep the systems coupled.

## 5. Branch by abstraction
1. Introduce an abstraction (interface) over the component to replace; make all callers use it, with the old implementation behind it.
2. Build the new implementation behind the same abstraction, merged to mainline but not active (flag or configuration).
3. Switch callers to the new implementation gradually; compare behaviour where possible.
4. Remove the old implementation, and optionally the abstraction if it has no further use.
This avoids long-lived branches: all work integrates continuously.

## 6. Parallel change for data (expand, migrate, contract)
Example: split `name` into `given_name` and `family_name` in a live table.
1. **Expand:** add nullable `given_name`, `family_name` columns (online, no rewrite where the database supports it). Deploy code that writes both old and new columns.
2. **Backfill:** populate new columns for existing rows in small batches, idempotently, with progress tracking; verify counts and sample correctness.
3. **Switch reads:** deploy code that reads new columns (fall back to old if null during transition). Monitor.
4. **Stop writing old:** deploy code that no longer writes `name`.
5. **Contract:** after all running versions stop using `name` and the rollback window has passed, drop it.
Each step is a separate deploy, and each is reversible until contract. Large-table operations need the database-specific online-migration guidance in `database-engineering`.

## 7. Safety checklist for a refactoring change
- [ ] No change in public signatures, wire formats, persisted formats, CLI flags or config keys (or parallel change in progress).
- [ ] Exception types and messages that callers or tests depend on unchanged.
- [ ] Ordering, laziness and side-effect timing preserved.
- [ ] Logging, metric and trace names used by dashboards and alerts preserved.
- [ ] Concurrency properties unchanged (no new shared mutable state, locking scope preserved).
- [ ] Performance on known hot paths measured if indirection or allocation increased.
- [ ] Commits are small, each green, with messages naming the refactoring applied.
