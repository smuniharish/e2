# Federation review: email-based account linking and wildcard redirect URI

## Summary
There are two independent account-takeover (ATO) paths, and either one is enough on its own. Treat both as **critical** and fix them before any other federation work.

1. **Cross-IdP linking on an unverified `email` claim.** An attacker registers at Provider B with the victim's email address, logs in to the app, and is linked to, or lands in, the victim's existing account.
2. **Wildcard redirect URI (`https://app.example.com/*`).** Authorization codes, and tokens if any front-channel response type is enabled, can be delivered to any path on the host. An open redirect, an attacker-influenced page, or a leaky page anywhere on that host then turns code theft into a session in the victim's account.

---

## 1. Attack paths

### Path A: email-claim linking
- The app keys identity on `email` when it should key on the immutable (`iss`, `sub`) pair.
- Provider B does not verify email ownership, so its `email` claim is attacker-controlled.
- Flow: the attacker creates `victim@corp.com` at Provider B, then clicks "Sign in with B". The app finds an existing user with that email, originally created via Provider A or a password, and links or logs in. The attacker now has full access.
- Variants to check:
  - **Pre-hijack.** The attacker registers first via B with the victim's email. The victim later signs up via A or a password and is merged into the attacker-owned account. The attacker keeps a linked login.
  - The `email_verified` claim is absent, or is present but ignored. Some providers send `email_verified: true` for addresses they never checked, so trust it only from providers whose verification you have confirmed.
  - The email changes at the IdP after linking. If the app re-links on every login by email, a later change at B can move the account.
  - Case and Unicode normalisation differences (`Victim@` vs `victim@`, homoglyphs).

### Path B: wildcard redirect URI
- A prefix or wildcard match means the authorization server will send the code to `https://app.example.com/anything`.
- Exploits:
  - Any **open redirect** on the host (`/logout?next=`, `/r?url=`) forwards the code or fragment to the attacker.
  - Any page that loads third-party content leaks the full URL through `Referer` or analytics. User-content pages and legacy or marketing paths do the same.
  - If the implicit or hybrid flow is enabled, tokens in the fragment survive redirects and are stolen directly.
- If PKCE is missing, or `state` is not bound to the user session, the stolen code can be redeemed or injected (login CSRF or code injection).
- **Mix-up risk:** with two authorization servers and no `iss` check in the response, a malicious or compromised provider can trick the client into sending a code from the honest provider to the wrong token endpoint.

---

## 2. Fixes

### Identity and linking policy (application)
1. **Key users on (`iss`, `sub`)** in a `federated_identities` table (`user_id`, `issuer`, `subject`, `linked_at`, `linked_via`). Email becomes a profile attribute, not an identifier.
2. **Never auto-link across providers by email.** Link only when:
   - the user is already authenticated to the existing account in the current session, **and** re-authenticates with the existing method (step-up, recent `auth_time`); **or**
   - the new provider is on an allowlist of providers known to verify email, **and** `email_verified === true`, **and** the user confirms ownership with a one-time, short-lived, single-use link sent to the address already on file.
3. **Provider B:** mark it `email_trust = none`. Its email claim is never used for linking or lookup. If B is the only login, create a new separate account.
4. **Pre-hijack defence:** on sign-up with an email that already exists as *unverified*, do not merge. Require verification. Unverified accounts cannot be claimed by a later login, and unverified placeholder accounts are invalidated when the real owner verifies.
5. **Notify** every verified channel whenever a new login method is linked, and list and revoke linked identities in account settings.
6. Normalise email (case-fold, NFKC) for comparison only. Never use it as a key.

### Client (relying party) OIDC configuration
- **Exact redirect URIs**, one per provider: `https://app.example.com/auth/callback/provider-a` and `.../provider-b`. Distinct URIs also protect against mix-up.
- **Authorization code + PKCE (S256)** for both providers. Disable implicit and hybrid response types.
- `state`: unguessable, single-use, and bound to the pre-login session cookie. `nonce`: fresh per request and compared with the ID token.
- Validate the `iss` response parameter (RFC 9207) where supported, and check that the callback's provider matches the one stored in the session.
- ID token validation: signature via the provider's JWKS with a pinned algorithm; exact `iss`; `aud` contains the client id (check `azp` if there are multiple audiences); `exp`/`iat` with seconds of leeway.
- Confidential client auth with `private_key_jwt` or mTLS where supported. Otherwise keep secrets in a secret manager and rotate them.
- Regenerate the app session id after the callback, and set cookies to `Secure; HttpOnly; SameSite=Lax`.

### Provider-side registration
- Replace the wildcard with the exact URIs at **both** providers. Remove unused or legacy URIs.
- Enforce PKCE at the provider, keep code lifetime short (≤1 min) and single-use, and revoke on reuse.

### Host hygiene
- Remove or allowlist all open redirects on `app.example.com`. Set `Referrer-Policy: no-referrer` (or `strict-origin`) on the callback, and keep third-party scripts off it. After consuming the code, immediately redirect to a clean URL.

---

## 3. Incident response for existing exposure
- **Query** for accounts with more than one linked identity where a Provider-B link was created by email match. Prioritise links added after the account was created, and links from new devices or IPs.
- For suspicious links: unlink, revoke sessions and refresh tokens, force re-authentication and MFA re-verification, and notify the account owners.
- Review logs for authorization callbacks hitting non-callback paths, and for redirects out through open redirectors.
- If takeover is confirmed, escalate to the security incident process and legal/privacy for breach-notification assessment.

## 4. Verification (acceptance tests)
- Login via B with an email matching an existing A user creates **no** link and does not log in to the existing account.
- Linking B requires an authenticated session plus re-authentication, and sends a notification.
- The authorization request with `redirect_uri=https://app.example.com/other` is rejected by both providers. Exact-string variants (trailing slash, extra query, different case) are also rejected.
- Missing or incorrect `state`, `nonce` or `code_verifier` is rejected. A reused code is rejected and its tokens are revoked.
- A code from Provider A presented at the B callback (mix-up) is rejected.
- Pre-hijack test: an unverified placeholder via B followed by the real sign-up via A gives no merge.
- Monitoring: alerts on new-identity links, linking spikes per provider, and callback errors.

## 5. Rollout
Stage the change with a pilot group. Keep a break-glass admin account outside federation, and pre-announce the one-time "confirm to link" flow to users who depend on B. Rollback must not re-enable email auto-linking.
