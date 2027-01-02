# Composer, tooling and frameworks

Freshness: checked against the Composer documentation (CLI commands, config schema, autoloader optimisation), the PHP-FIG PSR index and the Symfony release process pages; last reviewed 2027-01. Symfony 7.4 is the current LTS (bug fixes until November 2028, security fixes until November 2029) and 6.4 LTS receives security fixes until November 2027. Laravel versions and dates are not asserted here; confirm them at https://laravel.com/docs/releases before advising.

## 1. Composer lock and install mechanics
| Task | Command |
|---|---|
| Install exactly the lock (CI, production) | `composer install --no-interaction --prefer-dist` (add `--no-dev` for production) |
| Check manifest and lock consistency | `composer validate --strict` (fails if the lock is out of date) |
| Update one package and its direct needs | `composer update vendor/package --with-dependencies` |
| See why a version cannot be installed | `composer why-not vendor/package 3.0` |
| Check installed packages for advisories | `composer audit` (add `--locked` to audit the lock without installing) |
| List outdated direct dependencies | `composer outdated --direct` |

Rules:
- Applications commit `composer.lock`. Libraries usually do not ship one, but CI should test both lowest (`--prefer-lowest`) and highest dependency sets.
- Set `config.platform.php` to the production PHP version so resolution on a developer machine with a newer PHP does not select incompatible packages.
- Keep `require.php` honest (for example `"php": ">=8.3"`) and require extensions explicitly (`"ext-intl": "*"`).
- Avoid `*` and `dev-main` constraints in applications; use caret (`^2.4`) constraints and let the lock pin exact versions.
- `minimum-stability: dev` with `prefer-stable: true` is a smell in production applications; require unstable versions per package with `@dev` only when justified.

## 2. Advisory policy
Composer's `policy` configuration controls what happens during resolution:
- `policy.advisories.block` defaults to true: versions with known security advisories are excluded when updating or requiring packages. The older `audit.block-insecure` option is deprecated in favour of it.
- `policy.abandoned.block` defaults to false; abandoned packages are reported but not blocked.
- `policy.malware.block` defaults to true for versions flagged as malware and, unlike advisory blocking, also applies during `composer install` by default (`block-scope: all`).
- A `cooldown` policy can delay adoption of newly published versions.
- `--no-blocking` bypasses blocking for one run and `--no-audit` skips the post-command audit; treat both as exceptions that need a recorded reason.
- `composer audit` should still run in CI because the advisory database changes after the lock was created.

Triage: confirm the vulnerable code path is reachable, upgrade to the fixed version with `composer update vendor/package --with-dependencies`, and, if no fix exists, record an ignore entry with an expiry date and compensating control.

## 3. Autoloading
```json
{
  "autoload": { "psr-4": { "App\\": "src/" } },
  "autoload-dev": { "psr-4": { "App\\Tests\\": "tests/" } },
  "config": {
    "optimize-autoloader": true,
    "classmap-authoritative": true,
    "sort-packages": true,
    "platform": { "php": "8.3.0" }
  }
}
```
- `optimize-autoloader` (`-o`) converts PSR-4 rules to a class map for speed.
- `classmap-authoritative` (`--classmap-authoritative`, `-a`) stops falling back to the filesystem for unknown classes; classes generated at run time must then be handled separately.
- `apcu-autoloader` caches lookups in APCu; choose either authoritative class maps or APCu based on measurement.
- PSR-4 requires the file path to match the namespace and class name exactly, including case; case-insensitive filesystems on developer machines hide mismatches that fail on Linux.

## 4. PSR standards that matter in code review
| PSR | Subject | Review point |
|---|---|---|
| PSR-1, PSR-12 (and the PER Coding Style that supersedes PSR-12 in practice) | Basic and extended coding style | Enforce with a fixer rather than by hand |
| PSR-3 | Logger interface | Use placeholders (`{user}`) with context arrays, not string concatenation of sensitive data |
| PSR-4 | Autoloading | Namespace-to-directory mapping |
| PSR-6, PSR-16 | Caching | Type libraries against the interface |
| PSR-7, PSR-17 | HTTP messages and factories | Messages are immutable; `with*` methods return new instances |
| PSR-11 | Container | Avoid service-locator use inside domain code |
| PSR-14 | Event dispatcher | Listener order and stoppable events |
| PSR-15 | HTTP middleware and handlers | Middleware composition order |
| PSR-18 | HTTP client | Configure timeouts in the concrete client |
| PSR-20 | Clock | Inject time for testability |

Check the PSR index for status (accepted, deprecated, abandoned) before citing one.

## 5. Static analysis and style
PHPStan:
```neon
# phpstan.neon
parameters:
    level: 8
    paths: [src, tests]
    treatPhpDocTypesAsCertain: false
includes:
    - phpstan-baseline.neon   # legacy only; shrink over time
```
- Levels run from 0 to the maximum (`max`); raise the level one step at a time and keep the baseline shrinking.
- Framework extensions (Larastan for Laravel, phpstan-symfony, phpstan-doctrine) teach the analyser about magic methods and containers.

Psalm: `vendor/bin/psalm --taint-analysis` traces user input to sinks (SQL, shell, HTML, include); useful for security review even when PHPStan is the main checker.

Style: PHP-CS-Fixer with `@PER-CS` (or `@PSR12`) and `@PHP8xMigration` rule sets, or PHP_CodeSniffer; run `--dry-run --diff` in CI. Rector automates upgrades (`SetList` for PHP versions, framework sets); review its diffs like any other change.

## 6. Testing
PHPUnit:
```php
use PHPUnit\Framework\Attributes\DataProvider;
use PHPUnit\Framework\TestCase;

final class MoneyTest extends TestCase
{
    #[DataProvider('invalidAmounts')]
    public function testRejectsInvalidAmounts(int $minor): void
    {
        $this->expectException(InvalidArgumentException::class);
        new Money($minor, Currency::EUR);
    }

    public static function invalidAmounts(): iterable
    {
        yield 'negative' => [-1];
        yield 'min int' => [PHP_INT_MIN];
    }
}
```
- Recent PHPUnit versions use attributes (`#[DataProvider]`, `#[CoversClass]`) and require data providers to be static; check the version's release notes when upgrading.
- Pest offers a functional syntax on top of PHPUnit (`it('rejects negatives', fn () => ...)->throws(...)`), architecture tests and datasets.
- Run with `--random-order` where supported (or the `random-order` plugin) and with `failOnWarning`/`failOnDeprecation` to catch upgrade issues.
- Mutation testing with Infection measures test strength for critical modules.

## 7. Laravel specifics
- Mass assignment: declare `$fillable`; pass `$request->validated()` or `$request->safe()->only([...])` to `create`/`update`, never `$request->all()`. `Model::preventSilentlyDiscardingAttributes()` surfaces attributes dropped by `$fillable`.
- N+1: `Model::preventLazyLoading(! app()->isProduction())`; eager-load with `with('author', 'comments.user')`, `load()` and `withCount()`; use `chunkById()` or `lazy()` for large sets.
- Validation: Form Requests with `rules()` and `authorize()`; validate arrays with `'items.*.id' => ['required', 'integer']`.
- CSRF: the CSRF middleware is in the `web` group; `@csrf` in forms; exclude only webhook routes that verify signatures.
- Authorisation: policies and gates (`$this->authorize('update', $post)`); scope queries to the owner to prevent IDOR.
- Raw SQL: `DB::select('... where id = ?', [$id])`; avoid `DB::raw`/`whereRaw` with interpolated input; `orderBy` columns from an allow-list.
- Output: Blade `{{ }}` escapes; `{!! !!}` is raw.
- Deploy: `php artisan config:cache`, `route:cache`, `view:cache`, `event:cache`; `php artisan migrate --force` in the release step; queue workers restarted with `queue:restart`.

## 8. Symfony specifics
- Forms map only declared fields; `allow_extra_fields` should stay false for user-facing forms. CSRF protection is on by default for forms; stateless APIs use token authentication instead.
- Validation with constraints as attributes (`#[Assert\Email]`, `#[Assert\Length(max: 255)]`) and the `ValidatorInterface`; `#[MapRequestPayload]` maps and validates request bodies into DTOs.
- Doctrine N+1: fetch joins in DQL (`JOIN p.author a` with `SELECT p, a`), `EXTRA_LAZY` for large collections, and the profiler's database panel for query counts.
- Secrets: `bin/console secrets:set` with the vault per environment; keep the decryption key out of Git.
- Security: `security.yaml` firewalls and access control; voters for object-level authorisation; `#[IsGranted]` attributes.
- Deploy: `composer install --no-dev --optimize-autoloader`, `APP_ENV=prod`, `bin/console cache:clear` and `cache:warmup`, `doctrine:migrations:migrate --no-interaction`.

## 9. Upgrade procedure
1. Read the PHP migration guide for every minor version crossed (backward-incompatible changes, deprecations, new defaults such as the 8.4 JIT and bcrypt settings).
2. Raise `config.platform.php` and run `composer update` in a branch; resolve packages that do not support the target.
3. Run Rector with the target PHP set, then the fixer and static analysis.
4. Run tests with `error_reporting=E_ALL` and deprecations as failures.
5. For frameworks, upgrade one major version at a time using the official upgrade guide; for Symfony, remove deprecations on the last minor of the current major before jumping.
6. Canary the new runtime image; compare error rate, p99 latency, FPM worker memory and OPcache status with the old one.
