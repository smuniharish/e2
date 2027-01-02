# Fixing numeric and nullability defects in the billing module

## Diagnosis

| Defect | Why it is wrong | Observable symptom |
|---|---|---|
| Amounts stored as `double` | Binary floating point can't represent most decimal fractions exactly (`0.1 + 0.2 == 0.30000000000000004`). | Totals drift by a cent. Reconciliation fails. Tax rounding differs from the ledger. |
| `new BigDecimal(0.1)` | The constructor takes the exact binary value of the double, so you get `0.1000000000000000055511151231257827…`. | Values are "precise", but precisely wrong, and the errors propagate into every calculation. |
| `a.equals(b)` on `BigDecimal` | `equals` compares value **and scale**, so `10.0` ≠ `10.00`. | Duplicate-payment checks, "is paid in full" checks and `HashMap`/`HashSet` keys all misbehave. |
| Integer division for installments | `1000 / 3 = 333` per installment, and the remainder is discarded. | 1 cent (or more) disappears on every split. The invoice and the sum of its installments disagree. |
| `findDiscount()` returns `null` | Absence isn't part of the type, so callers forget the check. | `NullPointerException` in production for customers without a discount. |

## Fix 1: one money type and no `double`

Introduce a small immutable value type. It enforces currency scale and rounding in one place, and equality ignores representation:

```java
public record Money(BigDecimal amount, Currency currency) {
    public Money {
        Objects.requireNonNull(amount, "amount");
        Objects.requireNonNull(currency, "currency");
        // Normalise to the currency's minor unit; reject silent rounding of inputs.
        amount = amount.setScale(currency.getDefaultFractionDigits(), RoundingMode.UNNECESSARY);
    }
    public static Money of(String amount, Currency c) { return new Money(new BigDecimal(amount), c); }
    public static Money ofMinor(long minor, Currency c) {
        return new Money(BigDecimal.valueOf(minor, c.getDefaultFractionDigits()), c);
    }
    public Money plus(Money o)  { requireSameCurrency(o); return new Money(amount.add(o.amount), currency); }
    public Money minus(Money o) { requireSameCurrency(o); return new Money(amount.subtract(o.amount), currency); }
    public Money times(BigDecimal factor, RoundingMode mode) {
        return new Money(amount.multiply(factor).setScale(currency.getDefaultFractionDigits(), mode), currency);
    }
    public long toMinor() { return amount.movePointRight(currency.getDefaultFractionDigits()).longValueExact(); }
    private void requireSameCurrency(Money o) {
        if (!currency.equals(o.currency)) throw new IllegalArgumentException("currency mismatch");
    }
}
```

Because the constructor normalises the scale, the record's generated `equals`/`hashCode` treat `10.0` and `10.00` as equal, and the type is safe as a map key. Don't write `compareTo() == 0` at every call site; that's easy to forget. If you have to compare raw `BigDecimal`s anywhere else, use `a.compareTo(b) == 0` and never `equals`.

`setScale(..., UNNECESSARY)` in the constructor throws if a caller passes `10.005 USD`. Rounding then has to be an explicit decision (`times(rate, HALF_EVEN)`), so it can't happen silently. Whether to use HALF_EVEN (banker's) or HALF_UP is a **business/regulatory decision**. Confirm it with finance and record it. Don't guess.

**Construction rule:** build `BigDecimal` from a `String`, from `BigDecimal.valueOf(long, scale)`, or from `BigDecimal.valueOf(double)` (which uses the shortest decimal representation of the double) only at legacy boundaries. Never use `new BigDecimal(double)`. Ban it with static analysis (SpotBugs `DMI_BIGDECIMAL_CONSTRUCTED_FROM_DOUBLE`, or an ArchUnit/Error Prone rule).

**Persistence:** columns become `NUMERIC(19,4)` or `DECIMAL` (or `BIGINT` minor units plus a currency code). Migrate the existing `double` columns with a backfill that rounds once, with a documented rule, and reconcile totals before and after the migration.

## Fix 2: installment split that conserves every cent

Work in minor units, use floor division, and hand the remainder out deterministically:

```java
public static List<Money> split(Money total, int parts) {
    if (parts <= 0) throw new IllegalArgumentException("parts must be positive");
    long minor = total.toMinor();
    if (minor < 0) throw new IllegalArgumentException("negative total not supported");
    long base = minor / parts;
    long remainder = minor % parts;              // 0 <= remainder < parts
    var result = new ArrayList<Money>(parts);
    for (int i = 0; i < parts; i++) {
        long share = base + (i < remainder ? 1 : 0); // first installments absorb the extra cents
        result.add(Money.ofMinor(share, total.currency()));
    }
    return List.copyOf(result);
}
```

So 10.00 / 3 gives 3.34, 3.33, 3.33. Whether the extra cents go first or last is a product/legal choice, so document it. `toMinor()` uses `longValueExact()`, so an amount that overflows throws instead of wrapping.

## Fix 3: make absence explicit

```java
public Optional<Discount> findDiscount(CustomerId id) {
    return Optional.ofNullable(discountsByCustomer.get(id));
}

// caller
Money discounted = discountService.findDiscount(customerId)
        .map(d -> d.applyTo(subtotal))
        .orElse(subtotal);
```

Use `Optional` only for return types, not fields or parameters. Because the return type changes, the compiler finds every caller. That's the point: each one has to handle absence deliberately. If the method is public API used outside the module, keep a deprecated `@Deprecated(forRemoval = true)` nullable variant for one release. Add `@NullMarked` (JSpecify) plus NullAway or Error Prone on the package so any new `null` return fails the build.

## Verification

JUnit tests, each of which fails against the old code:

```java
@Test void equalityIgnoresTrailingZeros() {
    assertEquals(Money.of("10.00", USD), Money.of("10.0", USD));
    assertEquals(1, Set.of(Money.of("10.0", USD), Money.of("10.00", USD)).size());
}

@Test void doubleConstructorPrecisionIsNotUsed() {
    assertEquals(Money.of("0.30", USD), Money.of("0.1", USD).plus(Money.of("0.2", USD)));
}

@Test void rejectsUnroundedInput() {
    assertThrows(ArithmeticException.class, () -> Money.of("10.005", USD));
}

@Test void splitConservesTotal() {
    var parts = split(Money.of("10.00", USD), 3);
    assertAll(
        () -> assertEquals(List.of(Money.of("3.34", USD), Money.of("3.33", USD), Money.of("3.33", USD)), parts),
        () -> assertEquals(Money.of("10.00", USD),
                parts.stream().reduce(Money.ofMinor(0, USD), Money::plus)));
}

@Test void missingDiscountIsEmptyNotNull() {
    assertTrue(service.findDiscount(new CustomerId("none")).isEmpty());
}
```

Add a **property test** (jqwik) over random totals (0 to 10⁹ minor units) and `parts` from 1 to 120. It asserts that the parts sum exactly to the total, that no two parts differ by more than one minor unit, and that no part is negative. Add a test with `JPY` (0 decimals) so scale handling isn't hard-coded to 2.

**Regression against real data:** replay a sample of historical invoices through the old and new code and diff the totals. Every difference should be explainable as a double-rounding artefact. Review the differences with finance before release, because changing computed amounts affects customers and accounting.

**Gate:** run `./mvnw verify` (or `./gradlew build`) with the static-analysis rules above bound to the lifecycle, so `new BigDecimal(double)` and nullable returns can't come back.

## Trade-offs and uncertainty

- `BigDecimal` is slower and allocates more than `double` or `long`. For billing volumes that almost never matters. If profiling shows it does, `long` minor units internally is a valid alternative with the same guarantees.
- The `Optional` and `Money` changes break source compatibility for callers. Stage the migration (adapters at the boundaries) if other teams depend on the module.
- Rounding mode, the direction remainders are allocated, and the handling of currencies with non-standard minor units (or crypto) are business rules I can't infer from the code. They need an owner's sign-off.
