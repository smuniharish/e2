# Billing module: numeric and nullability fixes

## Diagnosis

| Defect | Why it is wrong | Observable symptom |
|---|---|---|
| Amounts stored as `double` | Binary floating point cannot represent most decimal fractions. `0.1 + 0.2 == 0.30000000000000004`, and sums drift over many line items. | Totals that are off by a cent, reconciliation mismatches |
| `new BigDecimal(0.1)` | The constructor takes the exact binary value of the double: `0.1000000000000000055511151231257827…` | Tax or discount results with 50+ digits, or wrong rounding |
| `a.equals(b)` on `BigDecimal` | `equals` compares value **and scale**, so `10.0` is not equal to `10.00`. `hashCode` differs too, so `HashSet` and `HashMap` keys break. | "Amount changed" false positives, duplicate keys |
| `total / n` installments with integer (or truncating) division | The remainder is dropped. `100.00 / 3` becomes three payments of `33.33`, and 0.01 is lost. | Sum of installments does not equal the invoice. Ledger imbalance. |
| `findDiscount()` returns `null` | The contract is not in the type, and callers forget the check | `NullPointerException` in production on customers with no discount |

## Fix 1: a `Money` value type

Replace `double` throughout with an immutable record that fixes the currency and scale in one place:

```java
import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.Currency;
import java.util.Objects;

public record Money(BigDecimal amount, Currency currency) implements Comparable<Money> {
    public Money {
        Objects.requireNonNull(amount, "amount");
        Objects.requireNonNull(currency, "currency");
        // Normalise scale so equals/hashCode are value-based for a given currency.
        amount = amount.setScale(currency.getDefaultFractionDigits(), RoundingMode.UNNECESSARY);
    }

    public static Money of(String amount, String currencyCode) {
        return new Money(new BigDecimal(amount), Currency.getInstance(currencyCode));
    }

    public static Money ofMinor(long minorUnits, Currency currency) {
        return new Money(BigDecimal.valueOf(minorUnits, currency.getDefaultFractionDigits()), currency);
    }

    public Money plus(Money other) {
        requireSameCurrency(other);
        return new Money(amount.add(other.amount), currency);
    }

    public Money times(BigDecimal factor, RoundingMode mode) {
        return new Money(amount.multiply(factor)
            .setScale(currency.getDefaultFractionDigits(), mode), currency);
    }

    @Override public int compareTo(Money o) {
        requireSameCurrency(o);
        return amount.compareTo(o.amount);
    }

    private void requireSameCurrency(Money o) {
        if (!currency.equals(o.currency))
            throw new IllegalArgumentException("currency mismatch: " + currency + " vs " + o.currency);
    }
}
```

Key points:

- Build from **strings** (`new BigDecimal("0.10")`) or from `BigDecimal.valueOf(double)`. `valueOf` uses `Double.toString`, so it gives `0.1`. Never use `new BigDecimal(double)`. Enable the static-analysis rule for this constructor (SpotBugs `DMI_BIGDECIMAL_CONSTRUCTED_FROM_DOUBLE`, or Error Prone) so it cannot come back.
- `RoundingMode.UNNECESSARY` in the constructor makes out-of-scale input such as `10.005 USD` throw instead of being rounded silently. Rounding is then always an explicit decision at the operation that produces extra digits (tax, discount, FX), using `HALF_EVEN` or whatever mode finance specifies.
- Because scale is normalised, record `equals` is correct: `Money.of("10.0","USD").equals(Money.of("10.00","USD"))` is `true`. Where a raw `BigDecimal` is compared anywhere else, use `compareTo(...) == 0` and never `equals`.
- An alternative is to store a `long` of minor units. It is faster and maps naturally to `BIGINT` columns, but it needs care for currencies with 0 or 3 decimals and for fractional rates. I would store `NUMERIC(19,4)` or minor units in the database and keep `Money` as the domain type.

## Fix 2: allocate installments without losing cents

Work in minor units and spread the remainder deterministically:

```java
public static List<Money> split(Money total, int parts) {
    if (parts <= 0) throw new IllegalArgumentException("parts must be positive: " + parts);
    long minor = total.amount().movePointRight(total.currency().getDefaultFractionDigits())
                      .longValueExact();
    long base = Math.floorDiv(minor, parts);
    long remainder = Math.floorMod(minor, parts);       // 0 <= remainder < parts
    List<Money> out = new ArrayList<>(parts);
    for (int i = 0; i < parts; i++) {
        out.add(Money.ofMinor(base + (i < remainder ? 1 : 0), total.currency()));
    }
    return List.copyOf(out);
}
```

`100.00 / 3` now gives `[33.34, 33.33, 33.33]`, which sums to `100.00`. `floorDiv` and `floorMod` keep negative totals (credit notes) correct. `longValueExact` throws instead of truncating if the input somehow carries more scale. Who receives the extra cent (first installment, or last) is a business rule: confirm it with finance and document it in Javadoc. For weighted splits (for example 30/70), use a largest-remainder allocation with the same invariant.

## Fix 3: make absence explicit in `findDiscount`

```java
/**
 * Finds the active discount for a customer.
 *
 * @return the discount, or empty when the customer has none
 */
public Optional<Discount> findDiscount(CustomerId id) {
    return Optional.ofNullable(repository.activeDiscountFor(id));
}

// caller
Money net = discounts.findDiscount(customerId)
    .map(d -> d.applyTo(gross))
    .orElse(gross);
```

The compiler now makes every caller handle the empty case. Do not use `Optional` for fields or parameters. Keep it as a return type. Use `Objects.requireNonNull` at constructors and public entry points so other nulls fail fast with a clear message. If the codebase uses JSpecify or Checker Framework nullness annotations, annotate the package `@NullMarked` and run NullAway or the checker in the build. That catches the remaining null dereferences at compile time. It is a larger rollout, so I suggest it as a follow-up.

## Verification (JUnit Jupiter)

```java
@Test
void equalityIgnoresTrailingZeros() {
    assertEquals(Money.of("10.00", "USD"), Money.of("10.0", "USD"));
}

@Test
void decimalArithmeticIsExact() {
    Money sum = Money.of("0.10", "USD").plus(Money.of("0.20", "USD"));
    assertEquals(Money.of("0.30", "USD"), sum);
}

@ParameterizedTest
@CsvSource({"100.00,3", "0.01,2", "-100.00,3", "999999.99,7", "0.00,4"})
void installmentsAlwaysSumToTotal(String total, int parts) {
    Money t = Money.of(total, "USD");
    List<Money> split = Installments.split(t, parts);
    assertAll(
        () -> assertEquals(parts, split.size()),
        () -> assertEquals(t, split.stream().reduce(Money.ofMinor(0, t.currency()), Money::plus)),
        () -> assertTrue(maxMinusMin(split) <= 1, "installments differ by at most one cent"));
}

@Test
void rejectsSubCentInput() {
    assertThrowsExactly(ArithmeticException.class, () -> Money.of("10.005", "USD"));
}

@Test
void missingDiscountReturnsGross() {
    when(repo.activeDiscountFor(ID)).thenReturn(null);
    assertEquals(GROSS, pricing.net(ID, GROSS));   // previously NPE
}
```

Also:

- Add a property-based test (jqwik) over random totals (`long` minor units, including negatives) and `parts` in 1..120. Assert the sum invariant and the "differ by at most one minor unit" invariant.
- Run a **golden-file regression** on a sample of real historical invoices, comparing old and new totals. Every difference should be explainable as a former rounding or lost-cent bug. Give finance the list before go-live, because some customer-facing totals will change by a cent.
- Gate on `./mvnw verify` (or `./gradlew build`) with the static-analysis rule for `new BigDecimal(double)` enabled.

## Trade-offs and risks

- **Data migration:** existing `double` columns may already hold values like `19.989999999`. Migrate with `BigDecimal.valueOf(d).setScale(2, HALF_EVEN)`, record the rows that changed, and have finance sign off.
- **Serialization:** JSON mappers must write amounts as strings or exact decimals. Configure Jackson with `WRITE_BIGDECIMAL_AS_PLAIN`, and make sure clients do not parse amounts back into JavaScript `number`.
- **Performance:** `BigDecimal` allocates and is slower than `double`. For billing volumes this is almost always negligible. Measure with JMH only if a hot path appears.
- **Unknown from the context:** which rounding mode the tax rules require and which currencies are in scope. `HALF_EVEN` and default fraction digits are assumptions to confirm.
