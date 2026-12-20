# Password and authenticator parameters

Freshness: verify parameters against current password storage guidance and your library documentation; last reviewed 2026-12. Calibrate on production hardware: hashing must be expensive for attackers but within the login latency and memory budget.

## 1. Password hashing parameters (minimums commonly recommended at last review)
| Algorithm | When to use | Minimum parameters | Notes |
|---|---|---|---|
| Argon2id | Default choice | memory 19 MiB, iterations 2, parallelism 1 (or equivalent trade-offs such as more memory with fewer iterations) | Memory-hard; resists GPU/ASIC cracking |
| scrypt | Argon2id unavailable | N = 2^17, r = 8, p = 1 | Memory-hard |
| bcrypt | Legacy systems | cost factor 10 or higher | Truncates input at 72 bytes; some libraries reject longer input; avoid pre-hashing without careful encoding |
| PBKDF2-HMAC-SHA256 | FIPS-validated environments | 600,000 iterations or more | Not memory-hard; needs high iteration count |
Rules:
- Use the library's encoded hash format, which stores algorithm, parameters and salt; let the library generate salts.
- Rehash on successful login when parameters or algorithm change (`check_needs_rehash` or equivalent).
- Upgrading a legacy fast-hash store: wrap existing hashes (`argon2id(legacy_hash)`), mark them, and replace with a direct hash at next login; force reset for accounts that never return.
- Optional pepper: a secret key held outside the database (secret manager or HSM), applied as an HMAC before hashing or by encrypting the hash; plan for rotation, which requires rehash at next login or reset.
- Protect the login endpoint from becoming a denial-of-service amplifier: rate limit per account and per source before hashing, and cap password length at a generous value (for example 64-128 characters) to bound work.

## 2. Password policy
- Minimum length 15 characters when the password is the only factor; minimum 8 when it is used only as part of multi-factor authentication; allow at least 64 characters; accept all printable ASCII characters, spaces and Unicode (count each code point as one character and normalise to NFC before hashing); verify the whole password without truncation.
- Check against breached and common password lists at registration and change; use k-anonymity range queries if calling an external breach service.
- No composition rules and no forced periodic rotation; require change on evidence of compromise.
- Allow paste and password managers.
- Show a strength meter; do not show hints.

## 3. Login hardening
- Generic error message for unknown user or wrong password; equalise response timing by hashing against a dummy hash for unknown users.
- Throttle by account and by source with exponential backoff; cap consecutive failed attempts per authenticator (federal guidance sets an upper bound of 100, after which that authenticator is disabled until rebound); avoid hard lockouts that enable denial of service against specific users, or combine soft lockout with notification.
- Detect credential stuffing: many accounts from one source, many sources for one account, high failure ratios.
- Require re-authentication (or step-up MFA) for sensitive actions: changing email, password, MFA, payout details, deleting account.

## 4. MFA implementation notes
### TOTP
- Shared secret at least 160 bits from a CSPRNG, stored encrypted.
- 30-second step, 6 digits, accept at most one step of drift either side.
- Reject reuse of a code within its validity window (store last accepted step).
- Rate limit verification attempts per account.

### WebAuthn / passkeys
- Registration: generate a random challenge per ceremony (at least 16 bytes), store it server-side, verify origin and RP ID, verify attestation only if policy requires specific authenticators, store credential id, public key, sign counter and transports.
- Authentication: verify challenge, origin, RP ID hash, user presence (and user verification when required), signature with the stored public key; handle sign counter per policy (synced passkeys often report 0).
- Allow multiple credentials per account and a way to name and remove them.
- Use a maintained server library rather than parsing CBOR and verifying signatures manually.

### SMS and email codes
- Acceptable only as low-assurance factors; vulnerable to SIM swap, interception and phishing. Short expiry (minutes), single use, rate limited.

### Push approvals
- Use number matching or displayed context; limit prompt frequency to reduce approval fatigue.

### Recovery codes
- Generate 8-10 single-use codes from a CSPRNG with at least 64 bits of entropy each (for example 13 base32 characters); store only hashes, and use a salted password hashing scheme rather than a plain hash for codes below 112 bits of entropy; show once; regenerating invalidates the old set.

## 5. Session parameters
| Setting | Guidance |
|---|---|
| Session id entropy | At least 64 bits of CSPRNG output; frameworks typically exceed this |
| Cookie | `__Host-` prefix, `Secure`, `HttpOnly`, `SameSite=Lax` or `Strict`, `Path=/` |
| Regeneration | On login, privilege elevation and MFA completion |
| Idle timeout | 15-30 minutes for sensitive applications; federal assurance levels recommend reauthentication after 1 hour of inactivity at the moderate level and 15 minutes at the high level; longer for low-risk consumer apps with re-authentication for sensitive actions |
| Absolute timeout | 8-24 hours for workforce apps (federal assurance levels recommend 24 hours at the moderate level and 12 hours at the high level); longer "remember me" only with a separate, revocable long-lived token |
| Logout | Invalidate server-side, clear cookie, revoke refresh tokens |
| Concurrent sessions | Visible to user with revoke option; revoke all on password or MFA change |

## 6. Account recovery design
1. User requests reset; respond identically whether or not the account exists.
2. Generate a single-use token with at least 128 bits of entropy; store only its hash with expiry (for example 15-60 minutes).
3. Send to a previously verified channel; never to an address supplied in the reset request.
4. On use: verify token hash and expiry, require a second factor if the account has MFA (or route to a stronger recovery process), set new password, invalidate token, invalidate all sessions and refresh tokens, notify all verified channels.
5. Support-assisted recovery: documented identity verification, waiting period for high-value accounts, audit trail and second-person approval.
6. Do not use knowledge-based security questions.

## 7. Authorization model implementation notes
- Represent permissions as fine-grained actions (`invoice.read`, `invoice.approve`); roles are bundles of permissions.
- Evaluate policy server-side with deny by default; keep the decision function pure and unit-testable.
- For ReBAC, store relationship tuples (subject, relation, object) and compute access via defined rewrites (editor implies viewer; member of group that is viewer of folder implies viewer of documents in folder). Use a dedicated authorization service when relationship graphs are large or shared across services.
- Record decisions for sensitive actions (who, what, which policy, result) for audit.
- Time-bound elevation: grant admin roles for a limited window with justification and approval, automatically revoked.
- Periodic access reviews: managers or resource owners confirm or remove access; remove dormant accounts and unused permissions.
