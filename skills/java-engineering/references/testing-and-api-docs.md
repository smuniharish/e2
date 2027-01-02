# Testing, build gate and API documentation

Assertion style for JUnit Jupiter, the build lifecycle that gates a change, dependency injection and typed configuration in Spring, and API documentation conventions with Javadoc. Freshness: JUnit 6 is current (Jupiter API is largely unchanged from JUnit 5); check the JUnit release notes before upgrading.

## 1. Assertions

- **Should:** Put the expected value first and the actual value second: `assertEquals(expected, actual)`. The failure message labels them that way, so reversed arguments produce misleading reports. AssertJ reverses the style (`assertThat(actual).isEqualTo(expected)`); pick one library per module and follow its order.
- Use `assertAll` to group related checks on one result so every failure is reported in one run, not just the first.
- Pass failure messages that are costly to build as a `Supplier<String>` (a lambda); it is evaluated only when the assertion fails.
- Assert exceptions with `assertThrowsExactly` when the exact type is part of the contract, or `assertThrows` when subtypes are acceptable; then assert on the returned exception's message or fields. Never use try/catch with `fail()`, and never assert only that "something" was thrown.
- Use `assertTimeout` for a duration limit that lets the code finish; use `assertTimeoutPreemptively` only when the code does not depend on thread-local state (it runs in a different thread, which breaks transactions and some mocks).
- Compare floating-point values with a delta; compare collections with ordered or unordered assertions deliberately.
- Use `assertEquals` only to test values; test `equals`/`hashCode` contracts with a dedicated tester rather than ad hoc assertions.

```java
@Test
void placesOrderWithReservedStock() {
    Order order = service.place(new PlaceOrder("C-1", "SKU-9", 2));

    assertAll("placed order",
        () -> assertEquals(OrderStatus.PLACED, order.status()),
        () -> assertEquals(2, order.quantity()),
        () -> assertNotNull(order.id(), () -> "id missing for " + order));
}

@Test
void rejectsZeroQuantity() {
    var ex = assertThrowsExactly(IllegalArgumentException.class,
        () -> service.place(new PlaceOrder("C-1", "SKU-9", 0)));
    assertEquals("quantity must be positive", ex.getMessage());
}
```

## 2. The build gate

- **Should:** Treat the project wrapper's full verification lifecycle as the gate for a change: `./mvnw verify` for Maven (compile, unit tests, package, integration tests and checks bound to `verify`) or `./gradlew build` for Gradle (which runs `check`). Running only `test` or a single test class is fine while iterating but is not evidence the change is ready.
- Use the checked-in wrapper (`mvnw`, `gradlew`) so everyone uses the pinned build tool version; verify the wrapper distribution checksum.
- Bind static analysis, coverage thresholds, dependency and licence checks, and Javadoc linting to the lifecycle (for example to `verify` or `check`) so the gate includes them, rather than running them as separate optional commands.
- Do not skip tests (`-DskipTests`, `-x test`) in the gate; quarantine flaky tests explicitly with an owner.
- Run integration tests with the Failsafe plugin (Maven) or a dedicated test suite (Gradle) so a failing integration test still lets post-integration clean-up run before the build fails.

## 3. Constructor injection and typed configuration (Spring)

- **Should:** Use constructor injection for required dependencies and keep the fields `final`; with a single constructor no `@Autowired` is needed. Components are then immutable, fully initialised and testable without a container. Use setter injection only for genuinely optional dependencies; avoid field injection.
- A long constructor signals a class doing too much; split it rather than switching to field injection.
- Bind configuration to typed, validated `@ConfigurationProperties` records instead of scattered `@Value` strings; see [Spring Boot](spring-boot.md#3-configuration-properties).

```java
@Service
public class OrderService {
    private final OrderRepository repository;
    private final Clock clock;

    public OrderService(OrderRepository repository, Clock clock) {
        this.repository = repository;
        this.clock = clock;
    }
}
```

## 4. API documentation (Javadoc)

The conventions are language-neutral: document the public contract (what, not how), each parameter, the return value, each error a caller can handle, thread-safety and deprecation, and reuse inherited documentation instead of copying it. Java specifics:

- Write a first sentence that summarises the element; it appears in summary tables.
- Document every `@param` (including type parameters as `@param <T>`), `@return` for non-void methods, and `@throws` for each checked exception and for unchecked exceptions that are part of the contract (invalid arguments, illegal state), stating the condition.
- Use `{@inheritDoc}` in overriding methods to reuse the supertype's text and add only what differs; missing `@param`, `@return` and `@throws` items on overriding methods are inherited automatically, so write them only when the override changes the contract.
- Use `{@code ...}` for code and literals, `{@link ...}` for references so the tool checks they exist.
- Deprecation: annotate with `@Deprecated(since = "2.3", forRemoval = true)` when removal is planned, and add a `@deprecated` tag explaining why and what to use instead, with `{@link}` to the replacement. Keep the annotation and the tag together.
- Use `@since` on new public API in libraries, and `@apiNote` or `@implSpec` where the distinction between contract and implementation matters.

```java
/**
 * Reserves stock for an order line.
 *
 * @param sku the stock-keeping unit to reserve; not blank
 * @param quantity units to reserve; must be positive
 * @return the reservation, or empty when stock is insufficient
 * @throws IllegalArgumentException if {@code quantity} is zero or negative
 * @since 2.4
 */
Optional<Reservation> reserve(String sku, int quantity);

/**
 * Reserves stock without a customer reference.
 *
 * @deprecated use {@link #reserve(String, int)}; customer references moved to orders.
 *             Scheduled for removal in 3.0.
 */
@Deprecated(since = "2.4", forRemoval = true)
Optional<Reservation> reserveLegacy(String sku, int quantity);
```

### Documentation linting

- `javadoc` runs doclint checks by default (`-Xdoclint`); keep it on and fail the build on doc errors for libraries. Enable the same checks at compile time with `javac -Xdoclint:all` (or a narrower set such as `-Xdoclint:all,-missing` while backfilling) so broken references and invalid HTML are found before release.
- Build Javadoc in the gate for published libraries (for example the Maven Javadoc plugin bound to `verify`, or `./gradlew javadoc` wired into `check`), not only at release time.
- Treat `missing` warnings on public API as debt to pay down; do not disable doclint entirely (`-Xdoclint:none`) to make a build pass.
