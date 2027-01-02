# Fixing money precision and nullability in a Java 21 billing module

## Diagnosis

| Defect | Why it's wrong | Symptom |
|---|---|---|
| Amounts stored as `double` | Binary floating point can't represent 0.10 exactly | `0.1 + 0.2 != 0.3`; totals drift by fractions of a cent |
| `new BigDecimal(0.1)` | Copies the already-inexact double exactly | `0.1000000000000000055511151231257827…` |
| `BigDecimal.equals` | Compares value **and scale** | `10.0` ≠ `10.00`; lookups in `HashMap`/`HashSet` fail |
| Integer-division installments | Truncation discards the remainder | 100.00 / 3 = 3 × 33.33 = 99.99, so one cent is lost |
| `findDiscount()` returns `null` | Callers dereference it | `NullPointerException` in billing paths |

## Fix

### 1. One money type, with a fixed currency and scale

```java
public record Money(BigDecimal amount, Currency currency) implements Comparable<Money> {
    public Money {
        Objects.requireNonNull(amount, "amount");
        Objects.requireNonNull(currency, "currency");
        // throws ArithmeticException if the value has more precision than the currency allows
        amount = amount.setScale(currency.getDefaultFractionDigits(), RoundingMode.UNNECESSARY);
    }
    public static Money of(String amount, String currencyCode) {
        return new Money(new BigDecimal(amount), Currency.getInstance(currencyCode));
    }
    public static Money ofMinor(long minor, Currency c) {
        return new Money(BigDecimal.valueOf(minor, c.getDefaultFractionDigits()), c);
    }
    public Money plus(Money o)  { requireSame(o); return new Money(amount.add(o.amount), currency); }
    public Money minus(Money o) { requireSame(o); return new Money(amount.subtract(o.amount), currency); }
    public Money times(BigDecimal factor, RoundingMode mode) {
        return new Money(amount.multiply(factor)
            .setScale(currency.getDefaultFractionDigits(), mode), currency);
    }
    public boolean isZero() { return amount.signum() == 0; }
    @Override public int compareTo(Money o) { requireSame(o); return amount.compareTo(o.amount); }
    private void requireSame(Money o) {
        if (!currency.equals(o.currency)) throw new IllegalArgumentException("currency mismatch");
    }
}
```

- Normalizing the scale in the constructor makes record `equals`/`hashCode` consistent: `Money.of("10.0","EUR").equals(Money.of("10.00","EUR"))` is true, because both normalize to scale 2. Inputs with extra precision (for example `10.005`) fail loudly rather than being rounded silently. Rounding happens only in named operations (`times`) with an explicit `RoundingMode`.
- For raw `BigDecimal` comparisons elsewhere, use `compareTo(...) == 0`, never `equals`.
- Build values from strings or minor units: `new BigDecimal("0.10")` or `BigDecimal.valueOf(10, 2)`. If a double is unavoidable at an external boundary, `BigDecimal.valueOf(double)` goes through `Double.toString` and gives `0.1`. Still, fix the boundary so doubles don't arrive at all.
- Persistence: use `NUMERIC(19,4)` or `DECIMAL` columns, or `BIGINT` minor units plus a currency column. Migrate existing `DOUBLE` columns carefully. Convert with `BigDecimal.valueOf(d).setScale(2, HALF_EVEN)`, reconcile the totals against the ledger, and report any rows whose values changed.
- Serialization: configure Jackson with `USE_BIG_DECIMAL_FOR_FLOATS` and write amounts as strings in JSON, so JavaScript clients don't reintroduce doubles.

### 2. Installment allocation that never loses a cent

```java
public static List<Money> split(Money total, int n) {
    if (n <= 0) throw new IllegalArgumentException("n must be positive");
    int scale = total.currency().getDefaultFractionDigits();
    BigInteger minor = total.amount().movePointRight(scale).toBigIntegerExact();
    BigInteger[] qr = minor.divideAndRemainder(BigInteger.valueOf(n));
    List<Money> parts = new ArrayList<>(n);
    for (int i = 0; i < n; i++) {
        // spread the remainder one minor unit at a time across the first installments
        BigInteger part = qr[0].add(i < qr[1].abs().intValue()
            ? BigInteger.valueOf(qr[1].signum()) : BigInteger.ZERO);
        parts.add(new Money(new BigDecimal(part, scale), total.currency()));
    }
    return List.copyOf(parts);
}
```

100.00 / 3 gives `[33.34, 33.33, 33.33]`. The remainder goes to the first installments; whether it should go first or last is a business and legal decision, so document it. The same pattern with weights (largest-remainder method) handles proportional splits, such as tax allocation across lines.

### 3. Remove `null` from `findDiscount`

```java
public Optional<Discount> findDiscount(CustomerId id, Instant at) {
    return Optional.ofNullable(repository.lookup(id, at));
}

Money net = findDiscount(customer, now)
    .map(d -> d.applyTo(gross))
    .orElse(gross);
```

Alternatively, return a `Discount.NONE` null object if "no discount" is a real domain value. Either way the contract becomes explicit. Annotate the package with JSpecify `@NullMarked` and run NullAway or Error Prone in the build, so any future null return fails compilation. Don't use `Optional` for fields or parameters; use it for return values only.

## Proof (tests)

```java
@Test void equalityIgnoresTrailingZeros() {
    assertEquals(Money.of("10.0", "EUR"), Money.of("10.00", "EUR"));
    assertEquals(Money.of("10.0","EUR").hashCode(), Money.of("10.00","EUR").hashCode());
}
@Test void noBinaryFloatingError() {
    assertEquals(Money.of("0.30","EUR"), Money.of("0.10","EUR").plus(Money.of("0.20","EUR")));
}
@Test void excessPrecisionRejected() {
    assertThrows(ArithmeticException.class, () -> Money.of("10.005", "EUR"));
}
@Test void splitPreservesTotal() {
    assertEquals(List.of(Money.of("33.34","USD"), Money.of("33.33","USD"), Money.of("33.33","USD")),
                 split(Money.of("100.00","USD"), 3));
}
@Property void splitSumsExactly(@ForAll @LongRange(min = -10_000_000, max = 10_000_000) long minor,
                                @ForAll @IntRange(min = 1, max = 60) int n) {
    Money total = Money.ofMinor(minor, Currency.getInstance("USD"));
    List<Money> parts = split(total, n);
    assertEquals(total, parts.stream().reduce(Money.ofMinor(0, total.currency()), Money::plus));
    BigDecimal max = parts.stream().map(Money::amount).max(Comparator.naturalOrder()).orElseThrow();
    BigDecimal min = parts.stream().map(Money::amount).min(Comparator.naturalOrder()).orElseThrow();
    assertTrue(max.subtract(min).compareTo(new BigDecimal("0.01")) <= 0);
}
@Test void missingDiscountReturnsGross() {
    when(repository.lookup(any(), any())).thenReturn(null);
    assertEquals(gross, service.netPrice(customer, gross));
}
```

Also run the test with a zero-decimal currency (JPY) and a three-decimal one (BHD, KWD). In addition:

- Add a regression test that reproduces the original cent-loss invoice from production data, or a synthetic equivalent.
- Add an ArchUnit or Error Prone rule banning `new BigDecimal(double)` (Error Prone's `BigDecimalLiteralDouble`) and the `double` type in the billing package.
- Run a reconciliation job after migration: the sum of old invoices versus the recomputed sums, with every difference explained.

## Trade-offs and uncertainty

- `BigDecimal` is slower and allocates more than `long` minor units. For billing volumes this rarely matters. If profiling shows it does, a `long`-minor-units representation with `Math.addExact` is a valid alternative, at the cost of fixed precision per currency.
- `RoundingMode.UNNECESSARY` in the constructor is strict on purpose. Sub-cent intermediate values, such as unit prices or tax rates, need their own type or a higher scale, with rounding at well-defined points. Check the rounding rules (HALF_EVEN vs HALF_UP, per-line vs per-invoice tax) with finance; they can be jurisdiction-specific.
- Changing `findDiscount` to `Optional` breaks source compatibility for every caller. That is intended, because it forces each call site to handle absence, but it needs a coordinated change.
