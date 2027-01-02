# Fixing money precision and nullability in the billing module

## Diagnosis

| Defect | Why it's wrong |
|---|---|
| Amounts stored as `double` | Binary floating point can't represent 0.10 exactly. Sums drift (`0.1 + 0.2 = 0.30000000000000004`) and rounding happens implicitly and inconsistently. |
| `new BigDecimal(0.1)` | This captures the exact binary value of the double: `0.1000000000000000055511151231257827…`. The error is now preserved faithfully in a "precise" type. |
| `equals()` comparisons | `BigDecimal.equals` compares value **and scale**, so `10.0` ≠ `10.00`. It also breaks `HashSet` and `Map` keys. |
| Integer-division installment split | `total / n` truncates, and the remainder cents disappear. 100.00 / 3 gives 33.33 × 3 = 99.99. |
| `findDiscount()` returns `null` | Callers dereference it and get an NPE. Nothing in the type signals "may be absent". |

## Fixes

### 1. A `Money` value type

Keep `BigDecimal` out of the rest of the domain. A record with a normalised scale makes equality meaningful:

```java
public record Money(BigDecimal amount, Currency currency) implements Comparable<Money> {
    public Money {
        Objects.requireNonNull(amount, "amount");
        Objects.requireNonNull(currency, "currency");
        // Normalise scale; throws if rounding would be needed (no silent precision loss).
        amount = amount.setScale(currency.getDefaultFractionDigits(), RoundingMode.UNNECESSARY);
    }

    public static Money of(String amount, String currencyCode) {
        return new Money(new BigDecimal(amount), Currency.getInstance(currencyCode));
    }

    public static Money ofMinor(long minorUnits, Currency c) {
        return new Money(BigDecimal.valueOf(minorUnits, c.getDefaultFractionDigits()), c);
    }

    public Money plus(Money o)  { requireSame(o); return new Money(amount.add(o.amount), currency); }
    public Money minus(Money o) { requireSame(o); return new Money(amount.subtract(o.amount), currency); }

    public Money times(BigDecimal factor, RoundingMode mode) {
        return new Money(amount.multiply(factor)
                .setScale(currency.getDefaultFractionDigits(), mode), currency);
    }

    public long minorUnits() { return amount.movePointRight(amount.scale()).longValueExact(); }

    @Override public int compareTo(Money o) { requireSame(o); return amount.compareTo(o.amount); }

    private void requireSame(Money o) {
        if (!currency.equals(o.currency))
            throw new IllegalArgumentException("Currency mismatch: " + currency + " vs " + o.currency);
    }
}
```

The compact constructor normalises scale, so `Money.of("10.0","EUR").equals(Money.of("10.00","EUR"))` is `true`, and `hashCode` stays consistent with it. Inputs that carry excess precision, such as `10.001 EUR`, fail fast. If you really do need sub-cent intermediate values (tax rates, FX), use a separate type. Don't let them leak into `Money`.

Other rules:
- Never call `new BigDecimal(double)`. Use `new BigDecimal("0.1")` or `BigDecimal.valueOf(0.1)`. The latter goes through `Double.toString` and gives `0.1`, but it's still a double at the boundary, so prefer strings or minor units.
- Outside `Money`, compare raw `BigDecimal`s with `compareTo(...) == 0`, never with `equals`.
- Persist amounts as `NUMERIC(19,4)`/`DECIMAL` or as `BIGINT` minor units, and JSON as strings. Add a migration for existing `double` columns. Existing values may already have drifted, so round them once, explicitly, with `HALF_EVEN`, and record that you did.

### 2. Installment split that conserves every cent

```java
public static List<Money> split(Money total, int parts) {
    if (parts <= 0) throw new IllegalArgumentException("parts must be > 0");
    long cents = total.minorUnits();
    long base = cents / parts;          // Java truncates toward zero; handle negatives (refunds) symmetrically
    long remainder = cents % parts;     // same sign as cents
    List<Money> result = new ArrayList<>(parts);
    for (int i = 0; i < parts; i++) {
        long extra = i < Math.abs(remainder) ? Long.signum(remainder) : 0;
        result.add(Money.ofMinor(base + extra, total.currency()));
    }
    return List.copyOf(result);
}
```

100.00 / 3 gives `[33.34, 33.33, 33.33]`. The first installments take the extra cent. Confirm that with the business, because some teams put it on the last installment instead. For weighted splits (for example 30/70), use a largest-remainder allocation over minor units.

### 3. Make absence explicit

```java
public Optional<Discount> findDiscount(CustomerId id, Sku sku) {
    return Optional.ofNullable(repository.lookup(id, sku));
}

// caller
Money price = discounts.findDiscount(customer, sku)
        .map(d -> d.applyTo(listPrice))
        .orElse(listPrice);
```

Use `Optional` only as a return type, not for fields or parameters. Annotate packages with JSpecify `@NullMarked`, and run NullAway or Error Prone (or the IntelliJ nullness checks) in the build so the compiler catches any new nullable return that isn't wrapped. If "no discount" is a real domain state, a `Discount.NONE` null object is an alternative.

## Verification

JUnit 5 + AssertJ:

```java
@Test void bigDecimalFromDoubleIsNotUsed() {
    assertThat(Money.of("0.10", "EUR").plus(Money.of("0.20", "EUR")))
        .isEqualTo(Money.of("0.30", "EUR"));
}

@Test void equalityIgnoresTrailingZeros() {
    assertThat(Money.of("10.0", "EUR")).isEqualTo(Money.of("10.00", "EUR"))
        .hasSameHashCodeAs(Money.of("10", "EUR"));
}

@Test void rejectsExcessPrecision() {
    assertThatThrownBy(() -> Money.of("10.001", "EUR")).isInstanceOf(ArithmeticException.class);
}

@ParameterizedTest
@CsvSource({"100.00,3", "0.01,3", "-100.00,3", "999999.99,7", "0.00,4"})
void splitConservesTotal(String total, int parts) {
    Money t = Money.of(total, "EUR");
    List<Money> s = split(t, parts);
    assertThat(s).hasSize(parts);
    assertThat(s.stream().reduce(Money.of("0", "EUR"), Money::plus)).isEqualTo(t);
    long max = s.stream().mapToLong(Money::minorUnits).max().orElseThrow();
    long min = s.stream().mapToLong(Money::minorUnits).min().orElseThrow();
    assertThat(max - min).isLessThanOrEqualTo(1);
}

@Test void missingDiscountFallsBackToListPrice() {
    when(repository.lookup(any(), any())).thenReturn(null);
    assertThat(service.priceFor(customer, sku)).isEqualTo(listPrice);
}
```

Add a **property-based test** with jqwik. For random totals in minor units and `parts` in 1..120, the sum of the split must equal the total and every part must be within 1 cent of the others. Also add a `currency mismatch throws` test. For JPY (0 fraction digits), check that `Money.of("100", "JPY")` works and that `"100.5"` is rejected.

Add static guards so the old patterns can't return: an Error Prone or ArchUnit rule banning `new BigDecimal(double)` (Error Prone has `BigDecimalLiteralDouble`) and `BigDecimal.equals` (`BigDecimalEquals`), plus NullAway for nullness.

## Trade-offs and uncertainty

- `long` minor units are faster and simpler. `BigDecimal` handles arbitrary precision and unusual currencies. The `Money` record hides that choice, so you can switch later. JSR-354 (Moneta) is a mature alternative if you want a library.
- `RoundingMode.UNNECESSARY` in the constructor is deliberately strict. Legacy data migration may need an explicit `HALF_EVEN` rounding pass first.
- Which installment gets the extra cent, and what rounding mode applies to tax, are business or regulatory decisions, not technical ones. Confirm them with finance.
- Changing the persistence type is a data migration. Run it with reconciliation reports that compare old and new totals.
