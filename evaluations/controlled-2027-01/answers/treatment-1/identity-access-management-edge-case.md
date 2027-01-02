# Federated login: account takeover paths and the fixed configuration

## Summary
The current setup has two independent ways to take over accounts:

1. **Linking accounts by an unverified email claim.** An attacker signs up at Provider B with the victim's email address. Provider B does not verify the address, but the app links the accounts anyway, so the attacker is logged in as the victim.
2. **A wildcard redirect URI (`https://app.example.com/*`).** An attacker can have authorization codes or tokens sent to any path on the app's origin. That includes open redirects, user-controlled pages and pages with third-party scripts. The attacker can then swap the stolen code into their own session or use it directly.

Either flaw is enough on its own, and they make each other worse. Fix both. The fixes follow RFC 9700 (the OAuth 2.0 Security Best Current Practice) and the OIDC ID-token validation rules.

## Takeover path 1: unverified email leads to linking
**How it happens.**
1. The victim already has an account, created with a password or through Provider A (which verifies email), using `victim@corp.com`.
2. The attacker registers at Provider B with `victim@corp.com`. Provider B issues an ID token with `email=victim@corp.com`, and `email_verified` is either absent or `false`.
3. The attacker chooses "Sign in with Provider B". The app looks up the user by email, finds the victim and either links automatically or logs straight in.
4. The attacker now has full session access. They can add their own MFA, change the recovery email and lock the victim out.

**Variants to check:**
- **Pre-hijacking.** The attacker creates the Provider B identity *before* the victim signs up. When the victim registers later, the app merges the accounts and the attacker keeps a linked login.
- **Changed email at the provider.** The attacker later changes the email on their Provider B account to match a victim's. If the app re-links on every login, or updates the local email from the claim, the attacker gets in.
- **Case, Unicode and plus-address normalisation** that makes two different emails look the same.
- **Trusting `email_verified` from a provider that does not really verify.** Some providers set it carelessly, or it is verified only for some domains.

**Fix:**
- Key every external identity on the **(`iss`, `sub`) pair** in a `federated_identities(user_id, issuer, subject)` table. Never key on email. Emails change and are not unique across issuers.
- **No silent linking by email.** If a login from a new (`iss`, `sub`) has an email matching an existing account, do not log the user in. Instead, start an explicit linking flow:
  - the user first authenticates to the *existing* account with its current factors (password + MFA, or the already-linked provider), then
  - confirms the link, then
  - the app notifies every channel on the account.
- If you keep any convenience auto-linking, allow it only when the provider is on an allow-list of issuers known to verify email, **and** `email_verified=true`, **and** the email domain is authoritative for that issuer (for example, a workforce IdP for its own tenant domain). Treat Provider B as **non-verifying**: never use its email for linking or lookup.
- Record the email as an attribute with its own `verified` flag. Do not change it from claims without re-verifying.
- Fail closed when `email_verified` is missing.
- To close off pre-hijacking, require email verification by the app itself before an account created through Provider B can collide with, or merge into, a password sign-up.
- Treat linking and unlinking as sensitive actions: require recent authentication, log them and alert on them.

## Takeover path 2: wildcard redirect URI
**How it happens.** The authorization server will send a code to any URL under `https://app.example.com/`. The attacker builds an authorization request whose `redirect_uri` points at a path that leaks the URL, for example:
- an open redirect (`/logout?next=https://evil`) that forwards the code;
- a page that loads third-party analytics or ads, or lets users post content, so the code leaks through the `Referer` header or script access;
- a page with an XSS flaw.

The victim clicks a link while logged in at the provider, silently approves the request, and the code leaks. If there is no PKCE, or `state` is not bound to the session, the attacker replays the code at the real callback in their own browser (code injection) and gets logged in as the victim. If the implicit flow is still enabled, tokens leak in the fragment directly.

**Fix:**
- Register **exact** redirect URIs, one per provider. For example, `https://app.example.com/auth/callback/provider-a` and `https://app.example.com/auth/callback/provider-b`. No wildcards and no prefix matching. Do this at **both** providers' client registrations and in the app's own validation.
- Use the authorization code flow with **PKCE (S256)** and a confidential client. Authenticate the client with `private_key_jwt` or mTLS where the provider supports it; otherwise use a secret kept in a secret manager. Disable the implicit and password grants.
- Use a single-use `state` bound to the browser session, and a `nonce` checked against the ID token.
- Prevent mix-up between the two providers: use a distinct redirect URI per provider, record which provider each login was started with, and validate the `iss` in the authorization response (RFC 9207) where it is supported.
- Remove open redirects: allow-list `next`/`returnTo` values as relative paths only.
- Set `Referrer-Policy: no-referrer` (or `strict-origin`) on the callback page, load no third-party scripts there, and redirect away from the callback immediately after the code exchange.

## Corrected federation configuration (checklist)
| Item | Setting |
|---|---|
| Flow | Authorization code + PKCE S256; implicit/ROPC disabled |
| Redirect URIs | Exact, one per provider, HTTPS, no wildcard |
| CSRF / replay | `state` single-use, session-bound; `nonce` verified |
| ID token checks | Signature against the JWKS with the algorithm pinned; `iss` exact; `aud`/`azp` = client id; `exp`/`iat` with small leeway |
| Identity key | (`iss`, `sub`); email is never a lookup key |
| Linking | Explicit, only after authenticating to the existing account; recent auth required; all channels notified |
| Provider trust | Provider B marked non-verifying; no auto-linking from it |
| Sessions | New session ID at login; existing sessions revoked if compromise is suspected |

## Remediation and verification
1. **Contain.** Turn off auto-linking immediately using a feature flag, and lock down the redirect registrations. Keep a tested break-glass admin login, and roll out to a pilot group first, because federation changes can lock users out.
2. **Investigate.** Find every (`iss`, `sub`) link created through Provider B where the email was not verified, and any link created shortly before a change to MFA or recovery details. Force re-authentication and notify the affected users. If takeover is confirmed, treat it as a security incident.
3. **Tests to add to CI:**
   - Provider B login with a colliding email is not linked.
   - `email_verified=false` or a missing claim is rejected for linking.
   - An unregistered or look-alike redirect URI is rejected by both the providers and the app.
   - A missing or wrong PKCE verifier fails.
   - A reused code fails and revokes the tokens issued from it.
   - Cross-provider `iss` mismatch and a wrong `aud` are rejected.
   - Open-redirect parameters that point off-site are rejected.
4. **Monitor.** Alert on linking, unlinking, recovery and MFA changes, and on first logins from a new issuer for accounts that already exist.

This needs review by a security engineer before rollout. Identity changes in production should go through change approval.
