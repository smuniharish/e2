# Account takeover paths in a two-provider OIDC federation — analysis and fix

## Summary

There are two separate ways to take over an account here, and either one is enough on its own:

1. **Email-based account linking with an unverified email claim.** The app treats `email` as an identity key, but one of the providers lets anyone claim any address.
2. **A wildcard redirect URI** (`https://app.example.com/*`). This lets an attacker steal authorization codes or tokens through any redirect-capable or attacker-influenced path on the domain.

Treat this as a high-severity incident. Fix the configuration, and also check whether either path has already been used.

## Path 1: pre-account and linking takeover via an unverified email

**How it works**
- The attacker creates an account at Provider B with `victim@corp.com`. Provider B does not verify email ownership.
- The attacker signs in to the app with Provider B. The ID token contains `email=victim@corp.com`. It may have no `email_verified` claim, or `email_verified=false`, and the app ignores it either way.
- The app finds the existing victim account (created through Provider A or a password) by email and **auto-links** Provider B's identity to it. The attacker is now signed in as the victim.
- A variant is the **pre-hijack**: the attacker signs in with Provider B *before* the victim ever registers. This creates an account keyed to the victim's email. When the victim later signs in with Provider A, the app links to the attacker-created account, and the attacker keeps a working login method.

**Root cause:** email is a mutable, provider-asserted attribute. It is not a stable identifier. The only stable, unique federated identity is the pair **(`iss`, `sub`)**.

**Fixes**
- Key federated identities on `(iss, sub)` in an `external_identities` table, with a unique constraint on the pair. Never look accounts up by email during login.
- **Disable automatic linking by email.** Linking should be an explicit action by a user who is already authenticated, for example "Connect Provider B" in account settings. It should require a fresh login to the existing account (step-up or re-authentication) and a confirmation email.
- If you keep just-in-time account creation from email, accept the email only when `email_verified === true` **and** the issuer is on an allow-list of providers known to verify email properly. Some providers, such as Entra ID multi-tenant, assert `email` values that the tenant controls. For those, use a provider-specific verified claim, or do not trust email at all.
- If a login presents a new `(iss, sub)` whose verified email matches an existing account, do not sign the user in. Ask them to sign in with their existing method and link from there.
- Notify the account owner whenever a new identity is linked, and give them a way to unlink it.
- Record the `iss`/`sub` and the linking events in an audit log.

## Path 2: authorization code or token theft via the wildcard redirect URI

**How it works**
- With `https://app.example.com/*` allowed, the attacker builds an authorization request with `redirect_uri=https://app.example.com/<any path>`. Some paths are exploitable:
  - an **open redirect**, such as `/logout?next=https://evil.tld`. The code or token is forwarded off-site in the URL, or leaks through the `Referer` header or a fragment that survives the redirect.
  - a page that loads third-party scripts, images or analytics. The code leaks through `Referer` or is read by the script.
  - user-controlled content, such as uploaded HTML or a subpath served from a CMS or static bucket.
  - path-confusion tricks, such as `/callback/../redirect`, encoded slashes, or `@` and `\` parsing differences, where the IdP's matching is lax.
- If implicit or hybrid flows are enabled, the tokens sit in the fragment and can be read directly. If only the code flow is used without PKCE, a stolen code can be redeemed.

**Fixes**
- Register **exact, fully qualified redirect URIs** at both providers, for example `https://app.example.com/auth/callback/provider-a`. Use no wildcards or patterns, no HTTP, and no localhost in production clients. Use separate clients for development and staging.
- Use a distinct callback per provider. This also prevents mix-up attacks: validate that `iss` in the response, or the RFC 9207 `iss` parameter, matches the provider you expect for that callback.
- Use the **authorization code flow with PKCE (S256)**, even for confidential clients, and disable the implicit and hybrid response types.
- Bind the flow with `state` tied to the user's session (a CSRF defence) and a `nonce` checked in the ID token. Make codes single-use and short-lived, which is the IdP's default.
- Fix any open redirect on the domain. Allow-list `next` parameters to relative paths only.
- Set `Referrer-Policy: no-referrer` or `strict-origin` on the callback, and load no third-party content on it.

## Token validation checklist

For every ID token, check:
- the signature against the issuer's JWKS, and pin the expected algorithm
- that `iss` equals the expected issuer exactly
- that `aud` contains your client ID, and `azp` if present
- `exp` and `iat`, with a small allowance for clock skew
- that `nonce` matches the one you sent

Do not accept tokens issued to other clients, the "confused deputy" problem.

## Detection and remediation

- Search the logs for accounts linked to more than one `(iss, sub)` where the link was created automatically, especially where Provider B was added after the account was created. Also search for accounts created through Provider B whose email later signed in through Provider A.
- Check for callback requests to paths other than the real callback, and for `redirect_uri` values that differ from the canonical ones.
- For suspicious links: unlink the identity, revoke sessions and refresh tokens, notify the affected users, and force re-authentication.
- Add regression tests:
  - login with `email_verified=false` does not link
  - a non-exact `redirect_uri` is rejected by the IdP configuration (a test against the staging IdP)
  - a mismatched `iss` on a callback is rejected

## Trade-offs

Removing automatic linking adds friction: users who own both providers must link them deliberately. This is the correct trade for an account-security boundary. Exact redirect URIs need a configuration change for each new environment. Manage them as code so that adding one is cheap.
