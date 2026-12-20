# Review checklist by vulnerability class

For each class: typical sources, sinks, controls that actually work, and red flags to look for in code. Verify framework behaviour against the installed version.

## Broken access control (object, function, property level)
- **Sinks**: data access by identifier, admin or privileged handlers, update handlers binding request bodies to models.
- **Effective controls**: server-side check of the caller's right to the specific object and action, derived from a verified identity; tenant or owner predicate inside the query; deny by default; allowlist of writable fields.
- **Red flags**: `findById(req.params.id)` with no owner filter; role checks only in the UI; authorization decided from a client-supplied role, tenant or user id; `Model.update(req.body)`; admin routes protected only by being unlinked; batch endpoints that check only the first item.

## SQL and NoSQL injection
- **Sources**: any request field, including sort and filter keys, JSON bodies with operator objects.
- **Effective controls**: parameterised queries or ORM query builders with bound values; identifiers (table, column, sort direction) chosen from an allowlist; for document stores, reject non-scalar values where a scalar is expected.
- **Red flags**: string concatenation or interpolation into query text; ORM `raw`/`text`/`extra` with formatted strings; `ORDER BY ${sort}`; passing a parsed JSON object straight into a document-store filter (operator injection such as `{"$ne": null}`).

## OS command injection
- **Effective controls**: avoid the shell; call the program with an argument array; validate arguments against an allowlist; use `--` to end options where the program supports it.
- **Red flags**: `shell=True`, `os.system`, `exec` of a concatenated string, `Runtime.exec(String)` with user data, building arguments that start with `-` from user input (option injection).

## Template and expression injection
- **Red flags**: rendering a template whose source text comes from users; passing user input to expression evaluators, `eval`, `Function`, reflection-based method invocation, or format strings that access attributes.
- **Effective controls**: user data only as template variables, never as template source; sandboxed engines only as defence in depth.

## Cross-site scripting
- **Effective controls**: framework auto-escaping left on; context-specific encoding for attributes, JavaScript strings and URLs; URL scheme allowlist (`https:`, `mailto:`) before placing user URLs in `href`/`src`; HTML sanitiser with an allowlist for rich text; Content Security Policy as a second layer.
- **Red flags**: `innerHTML`, `outerHTML`, `document.write`, `insertAdjacentHTML`, `dangerouslySetInnerHTML`, `v-html`, `|safe`, `{% autoescape off %}`, `Html.Raw`, building `javascript:` URLs, JSON embedded in a script block without escaping `<`.

## Path traversal and file handling
- **Effective controls**: map user input to server-chosen identifiers; if a path must be built, canonicalise and verify it is inside the base directory after resolving symlinks; generate stored filenames server-side; check size before reading fully; validate archive entry paths before extraction.
- **Red flags**: `open(base + filename)`; checks for `..` on the raw string before decoding; `zipfile.extractall` or equivalents on untrusted archives without entry validation; using the client-provided MIME type as truth.

## Server-side request forgery
- **Effective controls**: allowlist of destinations where possible; otherwise resolve the host, reject private, loopback, link-local and metadata addresses for every resolved IP, pin the connection to the validated IP, disable redirects or re-validate each hop, restrict schemes to `https`; route through an egress proxy with network-level denies.
- **Red flags**: fetching any user-provided URL; validating the hostname string but connecting via a separate DNS lookup (rebinding); following redirects by default; URL parsers that disagree between validation and request libraries.

## Deserialization and parsers
- **Effective controls**: data-only formats (JSON) bound to explicit types; safe loaders (`yaml.safe_load`); class allowlists for polymorphic deserialization; XML parsers with DTD and external entities disabled.
- **Red flags**: `pickle.loads`, `yaml.load` with an unsafe loader, Java `ObjectInputStream.readObject`, .NET `BinaryFormatter`, polymorphic type handling enabled globally, default XML factories in languages where external entities are enabled by default.

## Authentication and session
- **Red flags**: password hashing with fast hashes; comparing hashes or tokens with `==`; session id not rotated at login; long-lived sessions without idle timeout; password reset tokens that are predictable, reusable or not expiring; user enumeration via different error messages or timing; JWT verification that accepts the algorithm from the token header, accepts `none`, or skips audience and expiry checks.

## Cryptography misuse
- **Red flags**: ECB mode; CBC without a MAC; static or reused IV/nonce for GCM or ChaCha20-Poly1305; keys derived from passwords with a single hash; `Math.random`, `random.random`, `rand()` for tokens; custom constructions; hard-coded keys; TLS verification disabled; RSA without OAEP for encryption.
- **Effective controls**: high-level AEAD APIs from maintained libraries; OS CSPRNG (`secrets`, `crypto.randomBytes`, `SecureRandom`); keys from a key management service; constant-time comparison (`hmac.compare_digest`, `crypto.timingSafeEqual`, `MessageDigest.isEqual`).

## Concurrency and TOCTOU
- **Red flags**: read-check-write without a transaction or conditional update; file existence check followed by open; temporary files with predictable names; caches keyed without user or tenant; webhook or payment handlers that are not idempotent; global mutable state across requests.
- **Effective controls**: atomic conditional updates, `SELECT ... FOR UPDATE` within a transaction, unique constraints, idempotency keys, `O_CREAT|O_EXCL` or library temp-file APIs, per-request state.

## Logging, errors and secrets
- **Red flags**: logging request bodies, headers (Authorization, Cookie), tokens, passwords or full card numbers; returning stack traces or SQL errors to clients; secrets in source, config committed to the repository, or CI logs; secrets passed as command-line arguments visible in process lists.
- **Effective controls**: structured logging with field-level redaction; generic client errors with a correlation id; secrets from a secret store injected at runtime.

## Open redirect and CSRF
- **Red flags**: redirecting to a `next`/`returnUrl` parameter without allowlist; state-changing GET requests; CSRF protection disabled for JSON endpoints that accept cookie authentication; `SameSite=None` cookies without CSRF tokens.

## Infrastructure and CI definitions
- **Red flags**: IAM policies with `*` actions or resources; storage buckets with public access; security groups open to `0.0.0.0/0` on admin ports; CI workflows that check out and run untrusted pull-request code with access to secrets or write tokens; third-party actions or base images referenced by mutable tags.

## Dangerous APIs by language (starting points for search)
| Language | APIs to inspect |
|---|---|
| Python | `eval`, `exec`, `pickle`, `yaml.load`, `subprocess` with `shell=True`, `os.system`, `tarfile.extractall`, `requests` with `verify=False`, `random` for secrets, `jinja2.Template(user_text)` |
| JavaScript/TypeScript | `eval`, `new Function`, `child_process.exec`, `innerHTML`, `dangerouslySetInnerHTML`, `vm` module as a sandbox, `Object.assign`/deep merge with user objects (prototype pollution), `rejectUnauthorized: false` |
| Java | `Runtime.exec`, `ProcessBuilder` with shell, `ObjectInputStream`, `XMLInputFactory`/`DocumentBuilderFactory` defaults, `Statement.execute` with concatenation, SpEL/OGNL evaluation of input |
| C#/.NET | `BinaryFormatter`, `Process.Start` with shell, `SqlCommand` with concatenation, `Html.Raw`, `XmlDocument` with resolver enabled |
| Go | `os/exec` with `sh -c`, `text/template` for HTML (use `html/template`), `InsecureSkipVerify: true`, `math/rand` for tokens, `filepath.Join` with unchecked user paths |
| PHP | `eval`, `system`, `exec`, `unserialize`, `include` with user paths, `mysqli_query` with concatenation |
| C/C++ | `strcpy`, `sprintf`, `gets`, unchecked `memcpy` lengths, format strings from input, integer overflow in size calculations |

## Finding confidence levels
- **Confirmed**: complete path traced and either a failing test or unambiguous code evidence shows no effective control.
- **Needs review**: path plausible but depends on unknown configuration, deployment, or framework behaviour; state the missing fact.
- **Not actionable**: source not attacker-controlled, effective control present, or sink unreachable in supported configurations; record the evidence.
