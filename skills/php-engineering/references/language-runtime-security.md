# Language, runtime and security

Freshness: checked against the PHP manual, the PHP 8.0, 8.4 and 8.5 migration guides and the supported versions page on php.net; last reviewed 2027-01. Supported branches at review: 8.3 (security fixes until 2027-12-31), 8.4 (security fixes only since 2027-01), 8.5 and 8.6. Confirm at https://www.php.net/supported-versions.php before advising.

## 1. Comparison and type juggling
PHP 8.0 changed how numbers compare to non-numeric strings: the number is converted to a string and compared as strings. Results that matter in reviews:

| Expression | PHP 7.x | PHP 8.x | Why it matters |
|---|---|---|---|
| `0 == "foo"` | true | false | Old bypasses of `==` checks against 0 |
| `"1" == "01"` | true | true | Both numeric strings compare numerically |
| `"10" == "1e1"` | true | true | Exponent notation is numeric |
| `"0e1234" == "0e9999"` | true | true | "Magic hash" collisions with MD5/SHA1 hex output |
| `null == false` | true | true | Loose null checks hide missing values |
| `"abc" == 0` in `switch` | matched `case 0` | no match | `switch` uses loose comparison; prefer `match`, which is strict |

Rules:
- Use `===`/`!==` everywhere by default; `in_array($x, $list, true)` and `array_search($x, $list, true)` with the strict flag.
- Compare secrets with `hash_equals($known, $given)` (timing-safe); verify passwords only with `password_verify`.
- Validate numeric input with `filter_var($v, FILTER_VALIDATE_INT, ['options' => ['min_range' => 1]])` rather than `is_numeric`, which accepts `" 1e3"`-style strings.

## 2. strict_types and modern type features
`declare(strict_types=1);` must be the first statement of a file. It affects calls made from that file (and return values from functions declared in it); the callee's mode does not matter. Internal functions also throw `TypeError` in strict mode when given wrong scalar types.

Features by version (all verifiable in the migration guides):
- 8.1: enums (`enum Status: string`), readonly properties, `never` return type, first-class callable syntax `strlen(...)`, fibers.
- 8.2: readonly classes, DNF types `(A&B)|null`, `true`/`false`/`null` standalone types; dynamic properties deprecated (use `#[\AllowDynamicProperties]` only as a migration aid).
- 8.3: typed class constants, `#[\Override]`, `json_validate()`.
- 8.4: property hooks, asymmetric visibility, lazy objects, `#[\Deprecated]`, `new` without extra parentheses in member access, `array_find()` and related functions; implicitly nullable parameters (`Type $x = null`) deprecated, write `?Type $x = null`.
- 8.5: pipe operator, `#[\NoDiscard]` with `(void)` to discard intentionally, `clone($obj, ['prop' => $v])`, closures in constant expressions.
- 8.6: readonly properties may declare default values.

Property hooks and asymmetric visibility (8.4):
```php
<?php
declare(strict_types=1);

final class User
{
    public private(set) string $email;            // readable publicly, writable only inside the class

    public string $displayName {
        set(string $value) {
            $value = trim($value);
            if ($value === '') { throw new ValueError('display name required'); }
            $this->displayName = $value;
        }
    }

    public function __construct(string $email, string $displayName)
    {
        $this->email = strtolower($email);
        $this->displayName = $displayName;
    }
}
```
Pipe operator (8.5): `$slug = $title |> trim(...) |> strtolower(...) |> (fn($s) => preg_replace('/\W+/', '-', $s));` Each stage must take exactly one argument; keep pipelines short and readable.

Enums: use `BackedEnum::from()` when invalid input is a programming error (throws `ValueError`) and `tryFrom()` at trust boundaries (returns null). Enums cannot hold state; add methods and interfaces instead of parallel constant maps.

## 3. Dangerous functions and inputs
| API | Risk | Safe approach |
|---|---|---|
| `unserialize($input)` | Object injection: magic methods (`__wakeup`, `__destruct`, `__unserialize`) run on attacker-chosen classes; gadget chains in dependencies | Never on untrusted data, even with `['allowed_classes' => false]` (the manual warns against it); use `json_decode` |
| `include`/`require` with a variable | Local file inclusion, remote inclusion if `allow_url_include=On` | Map keys to fixed paths; `allow_url_include=Off` (default) |
| `eval`, `assert` with strings, `create_function` (removed in 8.0) | Code execution | Remove; use closures or dispatch tables |
| `extract($_POST)`, variable variables | Overwrites local variables | Explicit assignment |
| `exec`, `shell_exec`, `system`, `passthru`, backticks | Command injection | Avoid; otherwise `escapeshellarg` each argument or `proc_open` with an argument array (PHP 7.4+) |
| `preg_replace` with `/e` | Removed in 7.0; legacy code review only | `preg_replace_callback` |
| `file_get_contents($url)` with user URL | SSRF, `phar://` and other wrappers | Validate scheme and host against an allow-list; use an HTTP client with timeouts |
| `mail()` headers from input | Header injection | Use a mailer library with validated addresses |

Phar deserialisation: since PHP 8.0 the `phar://` wrapper no longer unserialises metadata automatically on filesystem calls, but legacy 7.x systems remain exposed.

## 4. PDO and database access
```php
$pdo = new PDO('pgsql:host=db;dbname=app', $user, $pass, [
    PDO::ATTR_ERRMODE => PDO::ERRMODE_EXCEPTION,      // the default since PHP 8.0; set explicitly for clarity
    PDO::ATTR_EMULATE_PREPARES => false,              // real server-side prepares where the driver supports them
    PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_ASSOC,
]);

$ids = array_map('intval', $requestedIds);
$in = implode(',', array_fill(0, count($ids), '?'));
$stmt = $pdo->prepare("SELECT id, title FROM posts WHERE author_id = ? AND id IN ($in)");
$stmt->execute([$authorId, ...$ids]);
```
- Placeholders bind values only; table names, column names, sort directions and `LIMIT` in some drivers need allow-lists or integer casts.
- Wrap multi-statement changes in `beginTransaction()`/`commit()` with `rollBack()` in a `catch`.
- For MySQL, set the charset in the DSN (`charset=utf8mb4`) rather than `SET NAMES`, so the driver escapes correctly.

## 5. Password hashing and randomness
- `password_hash($p, PASSWORD_DEFAULT)` currently uses bcrypt; PHP 8.4 raised the default bcrypt cost from 10 to 12. Bcrypt truncates input at 72 bytes; `PASSWORD_ARGON2ID` (when compiled with Argon2 support) has no such limit.
- Store the full hash string (algorithm and cost are embedded); call `password_needs_rehash` after a successful verify to upgrade old hashes.
- Use `random_bytes()` and `random_int()` for tokens; never `rand`, `mt_rand` or `uniqid` for security values.
- Use libsodium (`sodium_crypto_secretbox`, `sodium_crypto_box`) or OpenSSL AEAD modes for encryption; do not build your own.

## 6. OPcache and JIT
Baseline production settings (measure and adjust):
```ini
opcache.enable=1
opcache.memory_consumption=256        ; MB; raise if opcache_get_status() shows low free memory or oom restarts
opcache.interned_strings_buffer=16
opcache.max_accelerated_files=20000   ; above the number of PHP files in the release
opcache.validate_timestamps=0         ; immutable deploys; reload FPM on release
opcache.preload=/app/config/preload.php   ; optional; measure, and note it is incompatible with some code that redeclares classes
opcache.preload_user=www-data
; JIT is disabled by default since 8.4 (opcache.jit=disable, opcache.jit_buffer_size=64M)
; opcache.jit=tracing                 ; enable only after a benchmark shows a gain
```
- Since PHP 8.4, if JIT is enabled and fails to initialise, PHP raises a fatal error rather than silently continuing; test the configuration in the target image.
- JIT gains are largest for CPU-bound code (numeric loops, parsers); database-bound web requests usually see little change. Compare throughput and p99 with the same load.
- `opcache_get_status(false)` fields to watch: `opcache_hit_rate`, `memory_usage.free_memory`, `opcache_statistics.oom_restarts` and `hash_restarts`.

## 7. PHP-FPM sizing worked example
Container: 2 vCPU, 2 GiB memory. Measured under load: average worker RSS 60 MiB (private, excluding shared OPcache memory), OPcache shared segment 256 MiB, FPM master and sidecar overhead 150 MiB.
- Memory budget for workers: 2048 - 256 - 150 - 300 (headroom for spikes) = 1342 MiB, so 1342 / 60 = about 22 workers.
- CPU check: if requests spend 70% of time waiting on I/O, 2 CPUs can serve roughly 2 / 0.3 = about 6-7 CPU-busy workers' worth; 22 workers is acceptable only because most are waiting. Load test to confirm CPU does not saturate first.
- Configuration:
```ini
pm = static
pm.max_children = 22
pm.max_requests = 1000          ; recycles workers to contain slow leaks in extensions
request_terminate_timeout = 30s ; must exceed the application's own timeouts
request_slowlog_timeout = 5s
slowlog = /proc/self/fd/2
pm.status_path = /fpm-status    ; protect from public access
```
- Watch `listen queue`, `max children reached` and `slow requests` on the status page; rising queue with idle CPU means upstream waits, not too few CPUs.
- `memory_limit` caps a single request; it does not bound the pool. The pool bound is `max_children x` worker memory.

## 8. Long-running runtimes
Laravel Octane, RoadRunner, FrankenPHP worker mode and Swoole keep the application booted between requests. Before adopting:
- Audit static properties, singletons and service container bindings that capture request data (current user, locale, tenant).
- Reset or scope state per request; close or recycle database connections; set a max-requests limit per worker.
- Measure gains against FPM with OPcache preloading first; the operational change is significant.
