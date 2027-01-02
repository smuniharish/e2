# Fixing money precision and nullability in a Java 21 billing module

## Diagnosis

| Defect | Why it's wrong | Symptom |
|---|---|---|
| Amounts stored as `double` | Binary floating point can't represent most decimal cents exactly (0.1 + 0.2 = 0.30000000000000004) | Totals off by a cent, and reconciliation mismatches |
| `new BigDecimal(0.1)` | Copies the *binary* value exactly: `0.1000000000000000055511151231257827...` | Tax and discount results drift, and rounding goes the wrong way at .5 boundaries |
| `equals()` to compare amounts | `BigDecimal.equals` compares value **and scale**, so `10.0` ≠ `10.00` | "Paid in full" checks fail, and `HashSet`/`HashMap` keys are duplicated |
| Installments by integer division | `1000 / 3 = 333` per part; 1 cent disappears | The sum of installments ≠ the invoice total |
| `findDiscount()` returns `null` | Callers dereference it without a check | `NullPointerException` in production on invoices with no discount |

## Fixes

### 1. A `Money` value type

Keep `BigDecimal` with a fixed scale per currency inside an immutable record, and make it the only way to pass amounts around.

```java
public record Money(BigDecimal amount, Currency currency) implements Comparable<Money> {
    public Money {
        Objects.requireNonNull(amount, "amount");
        Objects.requireNonNull(currency, "currency");
        int scale = currency.getDefaultFractionDigits();
        // Reject silent precision loss; callers must round explicitly.
        amount = amount.setScale(scale, RoundingMode.UNNECESSARY);
    }

    public static Money of(String amount, Currency c) { return new Money(new BigDecimal(amount), c); }
    public static Money ofMinor(long minor, Currency c) {
        return new Money(BigDecimal.valueOf(minor, c.getDefaultFractionDigits()), c);
    }
    public static Money zero(Currency c) { return ofMinor(0, c); }

    public Money plus(Money o)  { requireSame(o); return new Money(amount.add(o.amount), currency); }
    public Money minus(Money o) { requireSame(o); return new Money(amount.subtract(o.amount), currency); }
    public Money times(BigDecimal factor, RoundingMode mode) {
        return new Money(amount.multiply(factor)
                .setScale(currency.getDefaultFractionDigits(), mode), currency);
    }
    public long minorUnits() { return amount.movePointRight(amount.scale()).longValueExact(); }
    public boolean isZero() { return amount.signum() == 0; }

    @Override public int compareTo(Money o) { requireSame(o); return amount.compareTo(o.amount); }
    private void requireSame(Money o) {
        if (!currency.equals(o.currency)) throw new IllegalArgumentException("currency mismatch");
    }
}
```

Because the constructor normalises the scale, record `equals`/`hashCode` now treat `10.0` and `10.00` as the same value. For raw `BigDecimal` comparisons anywhere else, use `compareTo(...) == 0`, never `equals`.

Some currencies have 0 or 3 decimal places (JPY, KWD). `getDefaultFractionDigits()` handles them, though it returns -1 for pseudo-currencies such as XXX. Reject those at the boundary.

### 2. Construct `BigDecimal` correctly

```java
// wrong
new BigDecimal(0.1);
// right
new BigDecimal("0.1");
BigDecimal.valueOf(0.1);  // uses Double.toString -> "0.1"; ok only for legacy double input
```

Treat any remaining `double` input (legacy APIs, JSON) as a boundary problem. Parse JSON numbers as `BigDecimal` (Jackson: `DeserializationFeature.USE_BIG_DECIMAL_FOR_FLOATS`), or better, send amounts as strings or integer minor units. Store them in the database as `NUMERIC(19,4)`, or `BIGINT` minor units, never `FLOAT`/`DOUBLE`. That needs a migration (see trade-offs).

### 3. Split installments without losing cents

Work in minor units, hand out the remainder deterministically, and guarantee the parts sum to the total.

```java
public static List<Money> split(Money total, int parts) {
    if (parts <= 0) throw new IllegalArgumentException("parts must be > 0");
    long minor = total.minorUnits();
    long base = minor / parts;            // Java truncates toward zero
    long rem  = minor % parts;            // same sign as minor
    List<Money> out = new ArrayList<>(parts);
    for (int i = 0; i < parts; i++) {
        long extra = i < Math.abs(rem) ? Long.signum(rem) : 0;
        out.add(Money.ofMinor(base + extra, total.currency()));
    }
    return List.copyOf(out);
}
```

So 10.00 / 3 gives [3.34, 3.33, 3.33]. Negative totals (credit notes) work as well. Whether the extra cent goes to the first or the last installment is a business rule; document it. For proportional splits, such as tax allocation by line weight, use the largest-remainder method.

### 4. Remove the `null` from `findDiscount()`

```java
public Optional<Discount> findDiscount(CustomerId id, LocalDate on) {
    return Optional.ofNullable(repo.lookup(id, on));
}

// caller
Money discount = discounts.findDiscount(id, today)
        .map(d -> d.apply(subtotal))
        .orElse(Money.zero(subtotal.currency()));
```

If "no discount" is a common domain state, a `Discount.NONE` null object is another option. `Optional` makes the absence visible at compile time, though. To stop new nulls creeping in, add JSpecify `@NullMarked` on the package, and run NullAway or the Error Prone / IntelliJ null checks in the build.

## Proving the fix

JUnit 5 + AssertJ:

```java
@Test void decimalConstructionIsExact() {
    assertThat(Money.of("0.10", EUR).plus(Money.of("0.20", EUR)))
        .isEqualTo(Money.of("0.30", EUR));
}

@Test void equalityIgnoresScale() {
    assertThat(Money.of("10.0", EUR)).isEqualTo(Money.of("10.00", EUR));
    assertThat(Set.of(Money.of("10.0", EUR))).contains(Money.of("10.00", EUR));
}

@Test void rejectsSilentPrecisionLoss() {
    assertThatThrownBy(() -> Money.of("1.005", EUR)).isInstanceOf(ArithmeticException.class);
}

@ParameterizedTest
@CsvSource({"10.00,3", "0.01,2", "100.00,7", "-10.00,3", "0.00,4"})
void splitPreservesTotal(String amount, int parts) {
    Money total = Money.of(amount, EUR);
    List<Money> s = split(total, parts);
    assertThat(s).hasSize(parts);
    assertThat(s.stream().reduce(Money.zero(EUR), Money::plus)).isEqualTo(total);
    long max = s.stream().mapToLong(Money::minorUnits).max().orElseThrow();
    long min = s.stream().mapToLong(Money::minorUnits).min().orElseThrow();
    assertThat(max - min).isLessThanOrEqualTo(1);
}

@Test void missingDiscountIsZeroNotNpe() {
    when(repo.lookup(any(), any())).thenReturn(null);
    assertThat(service.priceFor(customer, subtotal)).isEqualTo(subtotal);
}
```

Also:
- Add a **property-based test** (jqwik) for `split`: for any total in [-10^9, 10^9] minor units and parts in [1, 1000], the parts sum to the total and differ by at most 1.
- Run **golden-file regression** on a sample of real invoices. Expect differences in the last cent wherever the old code was wrong; review and sign off on each one rather than hiding them.
- Add an **ArchUnit** or Error Prone / SpotBugs rule that bans `new BigDecimal(double)` (SpotBugs `DMI_BIGDECIMAL_CONSTRUCTED_FROM_DOUBLE`), bans `double`/`float` fields in billing packages, and bans `BigDecimal.equals`.

## Trade-offs and uncertainty

- **Data migration.** Existing `double` columns may already hold values like 19.989999999. Converting them needs an explicit rounding rule, usually `HALF_EVEN` or `HALF_UP` to the currency scale, plus a reconciliation report. Finance has to approve the policy.
- **Rounding mode** (`HALF_EVEN` vs `HALF_UP`) and *when* to round (per line or per invoice) are legal and accounting choices that vary by jurisdiction, especially for VAT. I assumed rounding per operation to the currency scale.
- **`RoundingMode.UNNECESSARY` in the constructor** is strict. It surfaces hidden precision loss as exceptions, which may expose latent bugs at first. Roll it out behind tests.
- **Changing an API** (`findDiscount` now returns `Optional`) is source-incompatible for callers. Update them in the same change, or add a new method and deprecate the old one.
- `BigDecimal` is slower than `long` arithmetic. That rarely matters for billing; a `long`-minor-units representation is the alternative if profiling says otherwise.
