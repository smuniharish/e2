# Spring Boot

Freshness: last reviewed 2027-01 against the Spring Boot 4.2 reference documentation and system requirements (4.2.1), the Spring Framework 7.1 reference, the Spring Boot 4.0 migration guide, and the spring.io generations API (OSS support: Boot 4.2 and 4.1; Boot 4.0 OSS ended 2026-12-31). Support end dates move only by announcement; recheck the generations page before planning an upgrade.

Contents: 1. Generations and baselines; 2. Auto-configuration; 3. Configuration properties; 4. Transactions and proxies; 5. Virtual threads; 6. Actuator exposure; 7. Observability; 8. Testing slices; 9. Upgrade path; 10. Failure modes and recovery; 11. Verification; 12. Version notes; 13. Limitations.

## 1. Generations and baselines

| Boot generation | Framework | Java | OSS support ends | Notes |
|---|---|---|---|---|
| 4.2.x (Nov 2026) | 7.1.x | 17+, tested up to 27 | 2027-12-31 | Current; Jakarta EE 11, Servlet 6.1 (Tomcat 11.0, Jetty 12.1) |
| 4.1.x (Jun 2026) | 7.0.x | 17+ | 2027-07-31 | |
| 4.0.x (Nov 2025) | 7.0.x | 17+ | 2026-12-31 (OSS ended) | Commercial support to 2027-12-31. Major-generation break: modular starters, Jackson 3, Undertow removed |
| 3.5.x | 6.2.x | 17+ | 2026-06-30 (OSS ended) | Commercial support to 2032-06-30; the last 3.x line |

Decision guidance:
- New services: start on the current 4.x line and a current LTS JDK (21 or 25). Java 17 is the floor, not a target.
- 3.5 and 4.0 applications: OSS fixes have stopped. Move 4.0 to 4.1 or 4.2 (a minor upgrade); move 3.5 to 4.x (section 9) or hold commercial support with a dated exit plan. Running an unsupported generation without either is a risk decision someone must own.
- Stay within one minor of current. Each Boot minor gets roughly 13 months of OSS support, so skipping two minors leaves no supported landing point.
- Build tooling floor for 4.2: Maven 3.6.3+, Gradle 8.14+ or 9.x; GraalVM 25+ for native images; Kotlin 2.2+ for Kotlin projects.

## 2. Auto-configuration

Auto-configuration classes are conditional (`@ConditionalOnClass`, `@ConditionalOnMissingBean`, `@ConditionalOnProperty`). Defining your own bean of the same type usually makes Boot back off.

Rules:
- To see what applied and why, start with `--debug` (or `debug=true`) for the conditions report, or call the `conditions` actuator endpoint in a non-production environment.
- Override by declaring a bean, not by excluding auto-configuration. Exclude (`@SpringBootApplication(exclude = ...)` or `spring.autoconfigure.exclude`) only when the whole feature is unwanted.
- In Boot 4 auto-configuration classes live in per-technology modules and packages (for example `org.springframework.boot.jdbc.autoconfigure.DataSourceAutoConfiguration`). Excludes copied from 3.x by class name fail to compile or silently do nothing when given as strings; recheck them.
- Adding a dependency can switch features on (a starter on the classpath activates its auto-configuration). Review dependency diffs for new starters, and check `dependency:tree` or `gradle dependencies` when behaviour changes after an upgrade.
- Your own auto-configuration for shared libraries: register it in `META-INF/spring/org.springframework.boot.autoconfigure.AutoConfiguration.imports`, keep conditions narrow, and test it with `ApplicationContextRunner`.

## 3. Configuration properties

Prefer typed, immutable, validated properties over scattered `@Value`.

```java
@ConfigurationProperties("payments.client")
@Validated
public record PaymentsClientProperties(
        @NotNull URI baseUrl,
        @DefaultValue("2s") Duration connectTimeout,
        @DefaultValue("5s") Duration readTimeout,
        @Min(1) @DefaultValue("3") int maxAttempts) {}
```

Enable with `@ConfigurationPropertiesScan` or `@EnableConfigurationProperties(PaymentsClientProperties.class)`.

Rules:
- Records and single-constructor classes use constructor binding, so values cannot change after startup.
- `@Validated` with Jakarta constraints fails startup on bad configuration; that is the point. A bad URL should stop the deploy, not surface at the first request.
- Relaxed binding maps `payments.client.read-timeout`, `PAYMENTS_CLIENT_READTIMEOUT` and similar forms to one property. Use the kebab-case form in files and document the environment-variable form for operators.
- Secrets come from the environment, a mounted file (`spring.config.import=configtree:...`) or a secret manager integration; never from a committed `application.yml`.
- Add `spring-boot-configuration-processor` so IDEs and the properties migrator know your keys.

## 4. Transactions and proxies

`@Transactional` works through a proxy by default. The proxy applies only to calls that enter the bean from outside.

| Pitfall | What happens | Fix |
|---|---|---|
| Self-invocation: `this.save()` calls a `@Transactional` method in the same class | No transaction, or the outer method's settings apply | Move the method to another bean, or inject the bean's own proxy; AspectJ weaving if the design needs it everywhere |
| `@Transactional` work in `@PostConstruct` | The proxy may not be fully initialised; do not rely on a transaction there | Use an `ApplicationReadyEvent` listener or a `TransactionTemplate` |
| Checked exception thrown | Default rollback is only for `RuntimeException` and `Error`; checked exceptions commit | `rollbackFor = Exception.class`, or since Framework 6.2 `@EnableTransactionManagement(rollbackOn = RollbackOn.ALL_EXCEPTIONS)` |
| Private or `final` method | Not intercepted by class-based proxies | Make the method non-private and non-final (protected and package-private methods are intercepted on class-based proxies since 6.0; interface proxies need public methods) |
| Annotation only on an interface with AspectJ mode | Ignored in AspectJ mode | Annotate the implementation class |
| Long external call inside a transaction | Holds a database connection and locks | Do the call before or after; keep transactions short |
| Lazy loading in views (open-in-view) | Boot registers `OpenEntityManagerInViewInterceptor` by default for web apps and logs a warning; queries run during rendering outside the service transaction | Set `spring.jpa.open-in-view=false` and fetch what the view needs in the service (fetch joins, entity graphs, DTO projections) |

`REQUIRES_NEW` suspends the current transaction and takes a second connection; under load it can exhaust the pool and deadlock. Use it only for work that must commit independently, such as an audit row.

## 5. Virtual threads

`spring.threads.virtual.enabled=true` (Java 21+) switches Tomcat/Jetty request handling and the auto-configured task executor and scheduler to virtual threads.

Decision guidance:
- Good fit: blocking I/O-heavy services (JDBC, blocking HTTP clients) that would otherwise need large platform thread pools.
- Poor fit: CPU-bound work, or code that holds monitors (`synchronized`) around blocking I/O on JDKs before 24, where the virtual thread pins its carrier. Boot's docs strongly recommend Java 24 or later when enabling virtual threads.

Consequences to plan for:
- Thread-pool properties (for example `server.tomcat.threads.max` and task-execution pool sizes) stop having an effect. Concurrency is now bounded by downstream resources, so the database connection pool becomes the real limit. Add explicit limits (semaphores, bulkheads, connection pool sizes) rather than relying on thread counts.
- Virtual threads are daemon threads. An application that only runs `@Scheduled` work can exit at startup; set `spring.main.keep-alive=true`.
- `ThreadLocal`-heavy libraries work, but per-thread caches lose their value when every task has a fresh thread.
- Diagnose pinning with JFR (`jdk.VirtualThreadPinned`) - see jvm-runtime-gc-profiling.md.

## 6. Actuator exposure

Defaults: only `health` is exposed over HTTP; JMX and HTTP exposure are separate. Access to all endpoints except `shutdown` and `heapdump` is unrestricted once exposed.

```yaml
management:
  server:
    port: 8081                # separate port, not routed publicly
  endpoints:
    access:
      default: none           # opt endpoints in explicitly
    web:
      exposure:
        include: "health,info,prometheus"   # quote in YAML; never "*" in production
  endpoint:
    health:
      access: read-only
      show-details: when-authorized
      probes:
        enabled: true
    info:
      access: read-only
    prometheus:
      access: read-only
```

Rules:
- `heapdump`, `threaddump`, `env`, `configprops`, `loggers` (write) and `shutdown` expose memory contents, secrets or control. Keep them off in production or behind authentication on an internal port. `env` and `configprops` values are sanitised by default; do not weaken `show-values` in production.
- With Spring Security and no custom `SecurityFilterChain`, Boot secures all actuators except health. Defining any custom chain makes Boot back off, so your chain must cover actuator paths; use `EndpointRequest.toAnyEndpoint()` in the matcher.
- `management.endpoints.access.max-permitted` caps access centrally (useful as a platform guard).
- Liveness and readiness health groups are enabled by default in Boot 4. Liveness checks only the process itself; do not add database checks to liveness or a database outage will restart every pod.

## 7. Observability

Boot instruments through Micrometer's Observation API: one instrumentation produces metrics and traces.
- Metrics: add a registry (for example Prometheus) and expose its endpoint on the management port. Watch tag cardinality: never tag by user id or raw URI.
- Tracing: Boot supports OpenTelemetry (OTLP) and Brave (Zipkin). Boot 4 adds `spring-boot-starter-opentelemetry`. Default sampling is 10% (`management.tracing.sampling.probability=0.1`); raise it only in low-traffic environments or with tail-based sampling downstream.
- Logs: put trace and span ids into the log pattern (Boot adds correlation ids to the default pattern when tracing is present), and consider structured logging (`logging.structured.format.console`) for machine parsing.
- Instrument `@Async` and executors with context propagation so traces do not break at thread hand-offs.

## 8. Testing slices

| Annotation | Loads | Use for |
|---|---|---|
| `@WebMvcTest` (module `spring-boot-webmvc-test`) | MVC infrastructure, controllers, advice, filters, converters | Request mapping, validation, error bodies, security rules |
| `@DataJpaTest` (module `spring-boot-data-jpa-test`) | JPA, repositories, embedded or Testcontainers DB; transactional per test | Queries, mappings, constraints |
| `@JsonTest` | JSON mappers | Serialization contracts |
| `@SpringBootTest` | Full context | Wiring and end-to-end paths; keep few |

Rules:
- Replace beans with `@MockitoBean` and `@MockitoSpyBean` (`@MockBean` and `@SpyBean` were removed in Boot 4).
- In Boot 4 `@SpringBootTest` no longer configures MockMvc or `TestRestTemplate` on its own: add `@AutoConfigureMockMvc` or `@AutoConfigureTestRestTemplate`, or use the new `RestTestClient`.
- Use Testcontainers with `@ServiceConnection` for real databases and brokers; H2 hides dialect, locking and migration differences.
- Each distinct mock set or property set creates a new cached context. Many unique combinations make the suite slow; standardise test configurations.
- `@DataJpaTest` rolls back each test, which hides commit-time failures (deferred constraints, `@TransactionalEventListener` after commit). Cover those with a non-transactional integration test.

## 9. Upgrade path

From 3.x to 4.x:
1. Upgrade to the latest 3.5.x first, fix all deprecation warnings, and get to a clean build on Java 17+ (preferably 21 or 25).
2. Add `spring-boot-properties-migrator` temporarily; it reports and remaps renamed properties at startup. Remove it after the migration.
3. Switch to Boot 4. Starters are now modular (`spring-boot-starter-<technology>` with matching `-test` starters). Notable renames: `spring-boot-starter-web` became `spring-boot-starter-webmvc`, `spring-boot-starter-aop` became `spring-boot-starter-aspectj`. Flyway and Liquibase need their starters. `spring-boot-starter-classic` and `spring-boot-starter-test-classic` exist as a temporary bridge, not a destination.
4. Jackson 3 is the default (packages `tools.jackson`; annotations remain in `com.fasterxml.jackson.annotation`). `spring.jackson.use-jackson2-defaults=true` keeps Jackson 2-like defaults during transition; the Jackson 2 module is deprecated. Run contract tests on every JSON payload: date, null and unknown-property handling can change.
5. Undertow is gone: move to Tomcat or Jetty. Spring Retry is no longer dependency-managed; Framework 7 has core retry support, or pin Spring Retry yourself.
6. Fix tests (`@MockitoBean`, MockMvc auto-configuration), then run the full suite, a startup smoke test with production configuration, and a canary.
7. Then move 4.0 to 4.1 to 4.2 one minor at a time, reading each release's notes.

Other 4.x changes that bite: optional dependencies are no longer packed into executable jars; the classic launcher is removed; `server.forward-headers-strategy` has no effect for WAR deployments; JSpecify nullability annotations change Kotlin nullability of Spring APIs.

## 10. Failure modes and recovery

| Symptom | Likely cause | Recovery |
|---|---|---|
| Data saved although the method threw | Checked exception without `rollbackFor`, or self-invocation bypassed the proxy | Set rollback rules or `RollbackOn.ALL_EXCEPTIONS`; move the method to another bean; add a test that asserts rollback |
| `LazyInitializationException` after disabling open-in-view | Views relied on lazy loading | Fetch in the service with fetch joins, entity graphs or DTO projections |
| Pool exhaustion and timeouts after enabling virtual threads | Unbounded concurrency hits the DB pool | Size pool and add bulkheads; check pinning with JFR on JDKs before 24 |
| App exits immediately after enabling virtual threads | Only daemon threads left (scheduler-only app) | `spring.main.keep-alive=true` |
| `/actuator/env` or `heapdump` reachable from the internet | `exposure.include="*"` or a custom security chain without actuator rules | Remove exposure, rotate any exposed secrets, add the management port and `EndpointRequest` rules |
| Feature silently on or off after an upgrade | Auto-configuration conditions changed or a starter was renamed | Conditions report, dependency tree diff, migration guide |
| JSON responses changed after Boot 4 | Jackson 3 defaults | `use-jackson2-defaults` as a bridge, then explicit mapper configuration and contract tests |
| All pods restart during a database outage | DB health indicator in the liveness group | Keep liveness to process checks; put dependencies in readiness only, and only if traffic should stop |

## 11. Verification

- Context and configuration: `ApplicationContextRunner` tests for custom auto-configuration; a startup test with production-like properties (validated `@ConfigurationProperties` fail fast).
- Transactions: integration tests that throw from inside service methods and assert nothing was committed; a test calling through the bean (not `this`).
- Actuator: an HTTP test that `/actuator/env`, `/actuator/heapdump` and unlisted endpoints return 401, 403 or 404 on the public port.
- Virtual threads: load test at the target concurrency with JFR enabled; check pinning events, pool wait time and p99.
- Upgrade: run with the properties migrator, compare `dependency:tree` before and after, run JSON contract tests and a canary with error-rate and latency comparison.

## 12. Version notes

| Item | Version context | Source |
|---|---|---|
| Boot generations and support dates | 4.2 (4.2.1 at review, OSS to 2027-12-31) and 4.1 (4.1.4, OSS to 2027-07-31) in OSS support; 4.0 (4.0.11) OSS ended 2026-12-31, commercial to 2027-12-31; 3.5 (3.5.16) OSS ended 2026-06-30, commercial to 2032-06-30; 2.7 commercial to 2029-06-30 | https://api.spring.io/projects/spring-boot/generations , https://spring.io/projects/spring-boot#support |
| Framework generations | 7.1 (7.1.1; Boot 4.2; OSS to 2027-12-31), 7.0 (Boot 4.0/4.1; OSS to 2027-07-31), 6.2 (Boot 3.4/3.5; OSS ended 2026-06-30, commercial to 2032-06-30) | https://api.spring.io/projects/spring-framework/generations |
| Boot 4.2 requirements | Java 17-27, Framework 7.1+, Maven 3.6.3+, Gradle 8.14+/9.x, Tomcat 11.0, Jetty 12.1, GraalVM 25+ | https://docs.spring.io/spring-boot/system-requirements.html |
| Boot 4.0 migration | Modular starters, renames, Jackson 3, Undertow removal, test changes, properties migrator | https://github.com/spring-projects/spring-boot/wiki/Spring-Boot-4.0-Migration-Guide |
| Transactions | Proxy behaviour, rollback rules, `rollbackOn` since 6.2 | https://docs.spring.io/spring-framework/reference/data-access/transaction/declarative/annotations.html |
| Virtual threads | Property, Java 21+, Java 24+ recommended, keep-alive | https://docs.spring.io/spring-boot/reference/features/spring-application.html , https://docs.spring.io/spring-boot/reference/features/task-execution-and-scheduling.html |
| Actuator | Exposure and access defaults, security back-off | https://docs.spring.io/spring-boot/reference/actuator/endpoints.html |
| Tracing, testing, configuration, auto-configuration | 10% default sampling; slice modules; `@Validated` and constructor binding; conditions report and excludes | https://docs.spring.io/spring-boot/reference/actuator/tracing.html , https://docs.spring.io/spring-boot/reference/testing/spring-boot-applications.html , https://docs.spring.io/spring-boot/reference/features/external-config.html , https://docs.spring.io/spring-boot/reference/using/auto-configuration.html |

## 13. Limitations

- Spring Security, Spring Data, Spring Cloud and WebFlux are covered only where they meet the points above; each has its own reference documentation and release train.
- Commercial support dates are the vendor's published dates; contract terms may differ.
- Pinning behaviour depends on the exact JDK and driver versions; measure rather than assume.
- The 4.0 migration notes are a selection; read the full guide and each minor's release notes for your dependency set.
