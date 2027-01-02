# Federated login: account takeover paths and configuration fix

## Summary
Two independent weaknesses can each lead to full account takeover:

1. **Email-based account linking with an unverified email claim**: this is a pre-authentication takeover. It can even happen before the victim has an account.
2. **Wildcard redirect URI (`https://app.example.com/*`)**: this lets an attacker steal the authorization code or token through any open redirect, user-content path or XSS-able page on the app host.

Treat both as critical. Fix the linking logic first, because it needs no user interaction beyond the attacker signing up.

## Takeover path 1: unverified email linking

**Mechanism**
- Provider B lets anyone register with any email address and does not verify it. It may still send `email` in the ID token, with `email_verified` either false or missing.
- The app looks up the local user by `email` and links or logs in to that account.
- The attacker registers at B with `victim@corp.com` and clicks "Sign in with B". The app resolves the victim's existing account, which was created via provider A or a password, and signs the attacker in.

**Variants to check**
- **Pre-hijacking**: the attacker signs in via B first, which creates an account for `victim@…`. Later the victim signs in via A and gets linked into the attacker-controlled account, so the attacker keeps access through B.
- The app trusts `email_verified` from a provider that always sets it to true, or that lets users change their email after verification.
- Email normalisation tricks: case, Unicode homoglyphs, `+` tags, Gmail dots. Mismatched normalisation can cause collisions.
- Tenant-wide providers (for example multi-tenant Entra ID) where `email`/`upn` can be set by any tenant admin and does not prove ownership.

**Fix**
- **Identity key = (`iss`, `sub`)**, never email. Store a `federated_identities` table keyed on issuer plus subject and pointing to a user.
- **No automatic linking by email.** Only link a new provider identity to an existing account when:
  - the user is already authenticated to that account (for example, logged in via A and clicking "Link B" in settings), or
  - the user proves control of the existing account through step-up (password/MFA, or a one-time link sent to the verified email on record), and
  - the new provider asserts `email_verified: true` **and** is on an allow-list of providers that are authoritative for email. Treat B as non-authoritative until it verifies emails.
- On first login from an unlinked `(iss, sub)` whose email matches an existing account, do not log in. Show "an account with this email already exists; sign in with your original method to link".
- Do not auto-create an account from an unverified email. Alternatively, create it in an "email unverified" state with no privileges and no ability to claim that email.
- Normalise emails consistently (lowercase, NFKC) for display and lookups, but never use them as the authority.
- Validate the ID token fully: signature against the provider JWKS, `iss` exact match per provider, `aud` = your client ID, `exp`/`iat`, and `nonce`. Keep separate configuration per provider so a token from B is never accepted as A (no mix-up).

## Takeover path 2: wildcard redirect URI

**Mechanism**
- With `/*` registered, the provider will send the authorization code to any path on the host. An attacker crafts an authorization URL with `redirect_uri=https://app.example.com/some/open-redirect?to=https://evil.tld` or a path that renders attacker content, such as user uploads, a Markdown preview or a page with third-party scripts.
- The code or token leaks via the `Location` header, the `Referer` header or script access. With the implicit flow, or with no PKCE or client authentication, the attacker redeems it and logs in as the victim.
- Some providers also match loosely (path traversal such as `/callback/../redirect`, or encoding tricks).

**Fix**
- Register **exact** redirect URIs only, for example `https://app.example.com/auth/callback/a` and `/auth/callback/b`. Use one per provider to help defend against mix-up attacks. No wildcards, no query-string variation, HTTPS only.
- Use the **authorization code flow with PKCE (S256)** for every client, and a confidential client secret or `private_key_jwt` on the server side. Disable implicit and hybrid `response_type`s that return tokens in the front channel.
- Bind each flow with a cryptographically random `state` (CSRF) and `nonce` (replay). Store both server-side or in a signed, `SameSite=Lax`, `HttpOnly` cookie and check them on callback.
- Check the `iss` parameter in the authorization response (RFC 9207) where supported.
- Remove open redirects: after-login `returnTo` must be a relative path validated against an allow-list.
- Set `Referrer-Policy: no-referrer` (or `strict-origin`) on callback pages and redirect immediately after the code exchange to strip the code from the URL.

## Target configuration (per provider)

| Setting | Value |
|---|---|
| Flow | Authorization code + PKCE S256 |
| Redirect URI | Exact, provider-specific callback |
| Client auth | `private_key_jwt` or secret stored in a vault |
| Scopes | `openid email profile` (minimum) |
| Identity key | `iss` + `sub` |
| Email trust | Only if `email_verified=true` AND provider is allow-listed as authoritative |
| Linking | Only from an authenticated session or after step-up |
| Token validation | sig, iss, aud, exp, nonce; JWKS cached with rotation |

## Remediation and response plan
1. **Immediately**: disable automatic email linking for provider B (or pause B logins), and replace the wildcard redirect with exact URIs in both provider consoles and in the app.
2. **Investigate** past exposure. Find accounts that had a B identity linked *after* the account was created by another method, and B logins from new IP addresses or devices shortly after linking. Look for callback hits on non-callback paths carrying `code=` in access logs.
3. **Contain**: for suspicious links, unlink B, revoke sessions and refresh tokens, force re-authentication and notify affected users. Involve incident response and privacy/legal if data was accessed, since breach notification may apply.
4. **Harden**: add the linking flow UI, show a notification email when an identity is linked, and offer users a list of linked identities they can remove.
5. **Test**: write automated tests for an unverified-email login attempt (must not reach the victim account), pre-hijack ordering, a redirect to a non-registered path (the provider must reject it), a missing or mismatched `state`/`nonce`, and a cross-provider token. Then run an external pentest on the auth flows.

## Residual risk
If a user's email account itself is compromised, verified-email linking is still only as strong as that mailbox. Require MFA or step-up for linking, and for sensitive actions after a new identity is linked.
