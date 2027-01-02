# Billing module: fixing money precision and nullability

## Diagnosis

| Defect | Why it's wrong | Observable symptom |
|---|---|---|
| `double` amounts | Binary floating point can't represent most decimal fractions (0.1, 0.01) exactly | `0.1 + 0.2 = 0.30000000000000004`; totals drift by a cent over many lines; rounding direction is unpredictable |
| `new BigDecimal(0.1)` | The constructor copies the exact binary value of the double | `0.1000000000000000055511151231257827…`, so the float error is now stored at full precision |
| `BigDecimal.equals` | `equals` compares value **and scale** | `10.0` vs `10.00` is `false`. This breaks equality checks, `HashSet`/`HashMap` keys and test assertions |
| Integer division for installments | `total / n` truncates and the remainder is dropped | A 100.00 invoice in 3 installments collects 99.99, and the customer is under-billed |
| `findDiscount()` returns `null` | Absence isn't part of the type, so callers forget to check | `NullPointerException` in the callers |

## Fix 1: a `Money` value type with one representation

Pick a single representation and enforce it in the constructor. I recommend a record wrapping `BigDecimal` at the currency's scale. Storing `long` minor units is also fine and is faster; choose one and use it everywhere.

```java
public record Money(BigDecimal amount, Currency currency) implements Comparable<Money> {
    public Money {
        Objects.requireNonNull(amount, "amount");
        Objects.requireNonNull(currency, "currency");
        // Normalise scale once so that equals/hashCode agree with numeric equality.
        // UNNECESSARY throws if the input carries more precision than the currency allows.
        amount = amount.setScale(currency.getDefaultFractionDigits(), RoundingMode.UNNECESSARY);
    }

    public static Money of(String amount, Currency c) { return new Money(new BigDecimal(amount), c); }
    public static Money ofMinor(long minor, Currency c) {
        return new Money(BigDecimal.valueOf(minor, c.getDefaultFractionDigits()), c);
    }

    public Money plus(Money o)  { requireSame(o); return new Money(amount.add(o.amount), currency); }
    public Money minus(Money o) { requireSame(o); return new Money(amount.subtract(o.amount), currency); }

    /** Multiplies by a rate and rounds once, with an explicit policy. */
    public Money times(BigDecimal factor, RoundingMode mode) {
        return new Money(amount.multiply(factor)
                .setScale(currency.getDefaultFractionDigits(), mode), currency);
    }

    public long minorUnits() { return amount.movePointRight(amount.scale()).longValueExact(); }

    @Override public int compareTo(Money o) { requireSame(o); return amount.compareTo(o.amount); }

    private void requireSame(Money o) {
        if (!currency.equals(o.currency)) throw new IllegalArgumentException("currency mismatch");
    }
}
```

Key decisions:

- **Build values from strings or `BigDecimal.valueOf`**, never `new BigDecimal(double)`. `BigDecimal.valueOf(0.1)` goes through `Double.toString` and produces `0.1`. Values from external input (JSON, the database) should arrive as strings or `DECIMAL` columns so they never pass through `double`. Configure Jackson with `USE_BIG_DECIMAL_FOR_FLOATS` and store amounts in `NUMERIC(19,4)`-style columns.
- **Fix equality**: the compact constructor normalises scale, so a record's `equals`/`hashCode` are numerically correct (`10.0` and `10.00` both become `10.00`). Where you compare raw `BigDecimal`s, use `compareTo(...) == 0`. Use `stripTrailingZeros()` only if you need a canonical hash key and can't normalise.
- **Round rarely and explicitly**: do it where business rules require (tax, proration), with a named `RoundingMode` (`HALF_EVEN` is a common default for banking, `HALF_UP` is typical on invoices). Rounding policy is a **business/finance decision**; confirm it with finance. Don't guess.
- Add an ArchUnit or Error Prone check, or at minimum a grep in CI, that fails on `double`/`float` in the billing package and on `new BigDecimal(` with a non-string argument.

## Fix 2: installment allocation that never loses cents

Work in minor units and distribute the remainder deterministically:

```java
public static List<Money> split(Money total, int installments) {
    if (installments <= 0) throw new IllegalArgumentException("installments must be positive");
    long minor = total.minorUnits();
    if (minor < 0) throw new IllegalArgumentException("total must not be negative");
    long base = minor / installments;
    long remainder = minor % installments;          // 0 <= remainder < installments
    var parts = new ArrayList<Money>(installments);
    for (int i = 0; i < installments; i++) {
        // The first `remainder` installments carry one extra minor unit.
        parts.add(Money.ofMinor(base + (i < remainder ? 1 : 0), total.currency()));
    }
    return List.copyOf(parts);
}
```

100.00 / 3 gives `[33.34, 33.33, 33.33]`, which sums to exactly 100.00. Whether the extra cent goes on the first or the last installment is a policy choice; document it. For proportional splits (for example a discount allocated across lines by weight), use the largest-remainder method so the pieces always add back to the original total.

## Fix 3: make absence explicit

```java
/** @return the discount applicable to the customer on the date, or empty if none applies */
public Optional<Discount> findDiscount(CustomerId id, LocalDate on) {
    return repository.findActive(id, on);           // repository already returns Optional
}

// Caller
Money net = findDiscount(id, today)
        .map(d -> d.applyTo(gross))
        .orElse(gross);
```

- Use `Optional` only for return values. Don't use it for fields or parameters.
- Mark the package `@NullMarked` (JSpecify). Then run NullAway (with Error Prone) or the IDE's null analysis so that a future `return null` or an unchecked dereference fails the build. `Objects.requireNonNull` in constructors makes invalid state fail fast.
- Find every existing caller (`findDiscount(` usages) and convert them in the same change. A caller that still does `== null` on an `Optional` compiles but is always false.

## Verification

Write tests that **fail on the old code** first, then pass on the new code (JUnit Jupiter, expected value first):

```java
@Test void addingTenthsIsExact() {
    var eur = Currency.getInstance("EUR");
    assertEquals(Money.of("0.30", eur), Money.of("0.10", eur).plus(Money.of("0.20", eur)));
}

@Test void equalityIgnoresScale() {
    var usd = Currency.getInstance("USD");
    assertEquals(new Money(new BigDecimal("10.0"), usd), new Money(new BigDecimal("10.00"), usd));
}

@Test void rejectsSubCentPrecision() {
    assertThrows(ArithmeticException.class,
        () -> Money.of("0.001", Currency.getInstance("USD")));
}

@ParameterizedTest
@CsvSource({"100.00,3", "0.01,2", "999999.99,7", "0.00,4"})
void splitPreservesTotalAndSpread(String total, int n) {
    var usd = Currency.getInstance("USD");
    var parts = split(Money.of(total, usd), n);
    assertAll(
        () -> assertEquals(Money.of(total, usd),
                parts.stream().reduce(Money.ofMinor(0, usd), Money::plus)),
        () -> assertEquals(n, parts.size()),
        () -> assertTrue(parts.stream().mapToLong(Money::minorUnits).max().getAsLong()
                - parts.stream().mapToLong(Money::minorUnits).min().getAsLong() <= 1));
}

@Test void noDiscountYieldsGrossPrice() {
    when(repository.findActive(any(), any())).thenReturn(Optional.empty());
    assertEquals(gross, service.netPrice(customer, today));   // previously NPE
}
```

Also add:

- **A property test** (jqwik): for random totals in `[0, 10^9]` minor units and `n` in `[1, 60]`, the sum of the parts equals the total and no two parts differ by more than one minor unit.
- **A golden-file regression**: replay a sample of historical invoices through the old and new code. Investigate every cent of difference and show it to finance; some differences are the bug fix.
- **Gate**: `./mvnw verify` (or `./gradlew build`) with Error Prone + NullAway and `-Xlint:all`, and the ban on `double` in the billing package.

## Trade-offs and uncertainty

- `BigDecimal` is slower and allocates more than `long` minor units. For billing volumes this rarely matters. If profiling shows a hotspot, switch to `long` minor units behind the same `Money` API.
- Currencies with 0 or 3 decimal places (JPY, KWD) work because scale comes from `Currency`. Crypto or fractional-cent pricing (for example per-unit rates of 0.0042) needs a higher internal scale, with rounding only at the invoice-line level.
- Changing persisted types (double columns to `DECIMAL`) requires a data migration. Existing rows may already hold drifted values. Reconcile them before converting, and keep a rollback path.
- Changing `findDiscount`'s signature breaks source compatibility for any external caller. Treat it as an API change and, if needed, keep a deprecated method alongside it for one release.
