# Smells with before/after fixes

Each entry gives the symptom, why it costs readers, the safe fix sequence and a before/after example. The examples are small enough to run; the Python block and the TypeScript block each assert that the "after" version preserves behaviour. Treat every smell as a prompt to look: sometimes the "smelly" form is the clearest available.

## Safe fix sequence (applies to every smell)

1. Confirm tests cover the behaviour; add characterisation tests if not.
2. Make one named transformation (rename, extract, introduce parameter object, replace flag with two functions).
3. Run the tests and the type checker.
4. Commit or checkpoint; repeat.
5. Stop when the code reads clearly; do not continue into redesign without a reason (see `refactoring` for larger sequences).

## Catalogue

| Smell | Symptom | Reader cost | Typical fix |
| --- | --- | --- | --- |
| Mysterious name | data, tmp, mgr, flag, x2 at wide scope | reader decodes meaning from usage | rename to domain term; predicates for booleans |
| Long function | scrolling, many comments separating phases | must hold many details at once | extract phases into named functions at one abstraction level |
| Long parameter list | five or more positional parameters, repeated groups | call sites unreadable, easy to swap arguments | introduce a parameter or value object; keyword-only arguments |
| Flag argument | do_x(data, True) | call site meaning hidden; two behaviours in one body | split into two intention-named functions |
| Nested conditionals | arrow-shaped code | must track many branches | guard clauses; decision table; polymorphism if variation grows |
| Magic numbers and strings | 86400, "PENDING" scattered | meaning and coupled copies unclear | named constants or enums |
| Primitive obsession | amounts as floats, ids as raw strings, units implicit | rules duplicated, unit mix-ups | small value types with validation |
| Swallowed error | empty catch, catch-all that logs and continues | failures become silent wrong results | catch specific errors, add context, rethrow or handle deliberately |
| Lying or redundant comment | comment disagrees with code or restates it | reader trusts the wrong source | delete or rewrite as why; make the code say what |
| Query with side effect | get_user() also writes audit or caches mutably | callers cannot reason about calls | separate command and query |
| Duplicated knowledge | the same rule coded in several places | inconsistent updates | single source of truth for the rule |
| Feature envy | a function mostly reads another object's fields | logic far from its data | move the behaviour to the data's owner |
| Dead parameters and code | unused arguments, unreachable branches | reader wonders why they exist | remove with `dead-code-and-lifecycle` checks |
| Boolean soup | if a and not b or c and d | precedence and intent unclear | name intermediate predicates |

## Python examples

```python
from dataclasses import dataclass
from decimal import Decimal
import logging

log = logging.getLogger("billing")


# Smell: long parameter list with a repeated group, plus a flag argument.
def invoice_line_before(name, unit_price, qty, tax_rate, discount, round_up):
    total = unit_price * qty * (1 - discount) * (1 + tax_rate)
    if round_up:
        return name, total.quantize(Decimal("0.01"), rounding="ROUND_UP")
    return name, total.quantize(Decimal("0.01"), rounding="ROUND_HALF_EVEN")


# After: a value object for the cohesive group, and two intention-named functions.
@dataclass(frozen=True)
class Pricing:
    unit_price: Decimal
    quantity: int
    tax_rate: Decimal
    discount: Decimal = Decimal("0")

    def gross(self) -> Decimal:
        return self.unit_price * self.quantity * (1 - self.discount) * (1 + self.tax_rate)


CENT = Decimal("0.01")


def line_total_bankers(p: Pricing) -> Decimal:
    return p.gross().quantize(CENT, rounding="ROUND_HALF_EVEN")


def line_total_rounded_up(p: Pricing) -> Decimal:
    return p.gross().quantize(CENT, rounding="ROUND_UP")


p = Pricing(Decimal("19.99"), 3, Decimal("0.19"), Decimal("0.10"))
assert invoice_line_before("x", p.unit_price, 3, p.tax_rate, p.discount, True)[1] == line_total_rounded_up(p)
assert invoice_line_before("x", p.unit_price, 3, p.tax_rate, p.discount, False)[1] == line_total_bankers(p)


# Smell: primitive obsession with implicit units.
def timeout_before(retries):
    return retries * 1500  # milliseconds? seconds?


# After: the unit is in the name, and the rule is a named constant.
BACKOFF_STEP_MS = 1_500


def total_backoff_ms(retries: int) -> int:
    if retries < 0:
        raise ValueError(f"retries must be >= 0, got {retries}")
    return retries * BACKOFF_STEP_MS


assert all(timeout_before(r) == total_backoff_ms(r) for r in range(10))


# Smell: swallowed error turns a failure into a silent wrong value.
def parse_quantity_before(raw: str) -> int:
    try:
        return int(raw)
    except Exception:
        return 0


# After: catch the specific error, add context, let the caller decide.
class InvalidQuantity(ValueError):
    pass


def parse_quantity(raw: str) -> int:
    try:
        value = int(raw)
    except ValueError as exc:
        raise InvalidQuantity(f"quantity must be an integer, got {raw!r}") from exc
    if value <= 0:
        raise InvalidQuantity(f"quantity must be positive, got {value}")
    return value


assert parse_quantity("4") == 4
for bad in ("four", "", "-1"):
    try:
        parse_quantity(bad)
    except InvalidQuantity:
        pass
    else:
        raise AssertionError(bad)


# Smell: boolean soup.
def can_ship_before(u_active, u_blocked, addr_ok, admin, override):
    return u_active and not u_blocked and addr_ok or admin and override


# After: named predicates; same truth table.
def can_ship(active: bool, blocked: bool, address_valid: bool, admin: bool, override: bool) -> bool:
    customer_eligible = active and not blocked and address_valid
    admin_override = admin and override
    return customer_eligible or admin_override


from itertools import product

assert all(can_ship_before(*bits) == can_ship(*bits) for bits in product([False, True], repeat=5))
print("python before/after pairs are behaviour-equivalent")
```

Note on the error example: the "after" version deliberately changes behaviour for invalid input (it raises instead of returning 0). That is a bug fix, not a refactor; ship it as a separate, explicitly described change with tests for the new behaviour.

## TypeScript examples

```typescript
// Smell: flag argument and magic strings.
function formatUserBefore(name: string, email: string, forAdmin: boolean): string {
  if (forAdmin) return `${name} <${email}> [ADMIN VIEW]`;
  return name;
}

// After: two intention-named functions and no hidden mode.
function formatUserForAdmin(name: string, email: string): string {
  return `${name} <${email}> [ADMIN VIEW]`;
}
function formatUserPublic(name: string): string {
  return name;
}

// Smell: primitive obsession - ids are interchangeable strings.
function transferBefore(fromAccount: string, toAccount: string, amountCents: number): string {
  return `${fromAccount}->${toAccount}:${amountCents}`;
}

// After: branded types make swapped arguments a compile error.
type AccountId = string & { readonly __brand: "AccountId" };
type Cents = number & { readonly __brand: "Cents" };
function accountId(raw: string): AccountId {
  if (!/^[A-Z]{2}\d{6}$/.test(raw)) throw new Error(`invalid account id: ${raw}`);
  return raw as AccountId;
}
function cents(n: number): Cents {
  if (!Number.isInteger(n) || n <= 0) throw new Error(`amount must be a positive integer of cents: ${n}`);
  return n as Cents;
}
function transfer(from: AccountId, to: AccountId, amount: Cents): string {
  return `${from}->${to}:${amount}`;
}

// Smell: query that also mutates.
const cacheBefore = new Map<string, number>();
function getScoreBefore(user: string): number {
  const s = (cacheBefore.get(user) ?? 0) + 1; // reading increments a counter
  cacheBefore.set(user, s);
  return s;
}

// After: command and query separated.
const visits = new Map<string, number>();
function recordVisit(user: string): void {
  visits.set(user, (visits.get(user) ?? 0) + 1);
}
function visitCount(user: string): number {
  return visits.get(user) ?? 0;
}

function check(cond: boolean, msg: string): void {
  if (!cond) throw new Error(msg);
}
check(formatUserBefore("Ana", "ana@example.org", true) === formatUserForAdmin("Ana", "ana@example.org"), "admin");
check(formatUserBefore("Ana", "ana@example.org", false) === formatUserPublic("Ana"), "public");
const a = accountId("DE123456");
const b = accountId("FR654321");
check(transferBefore(a, b, 250) === transfer(a, b, cents(250)), "transfer");
// transfer(b, cents(250), a) would not compile: argument types differ.
getScoreBefore("u1");
check(getScoreBefore("u1") === 2, "before mutates on read");
recordVisit("u1");
recordVisit("u1");
check(visitCount("u1") === 2 && visitCount("u1") === 2, "query is repeatable");
console.log("typescript before/after pairs are behaviour-equivalent");
```

## Comments: keep, rewrite or delete

| Comment | Action |
| --- | --- |
| Restates the next line ("increment i") | delete |
| Explains a business rule's origin or a non-obvious constraint | keep; link the decision record or ticket |
| Describes what a block does | extract the block into a function with that name |
| Disagrees with the code | find which is right; fix one, delete the stale one |
| Commented-out code | delete; version control remembers |
| Warning about a consequence ("not thread-safe", "O(n^2) - n is capped at 50") | keep |
| Public API documentation | keep and maintain; it is part of the contract |

## Reviewer prompts

- Could a new team member predict what this function does from its name and signature alone?
- Are errors handled where enough context exists to act, and nowhere else?
- Does each comment say something the code cannot?
- Would a formatter or linter rule end this discussion permanently?
- Is any cleanup in this diff unrelated to the change and better split out?
