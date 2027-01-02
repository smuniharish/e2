# OIDC Federation: Account Takeover Paths and Fixes

## Summary

There are two independent account takeover (ATO) paths. Either one is enough to compromise accounts, and combined they are worse:

1. **Unverified-email account linking.** The app treats the `email` claim as a globally trusted identity key, so any IdP that lets users assert an arbitrary email can "become" any existing user.
2. **Wildcard redirect URI.** `https://app.example.com/*` lets an attacker send authorization codes or tokens to any path on the app origin, including open redirects or pages the attacker can influence, where they can be stolen.

**Severity:** Critical. Treat this as an active incident until you have checked the logs (see "Detection and response").

---

## Path 1: Cross-IdP linking on an unverified email

**Mechanism**
1. The victim has an account created through Provider A (`sub=A:123`, `email=victim@corp.com`).
2. The attacker registers at Provider B with `victim@corp.com`. Provider B does not verify email ownership.
3. The attacker signs in to the app with Provider B. The app sees `email=victim@corp.com`, finds the existing user and either auto-links `B:attacker-sub` to it or logs the attacker straight into it.
4. The attacker now has persistent access through their own B credentials. Resetting the victim's password at A does not remove that access.

**Variants to check:** the reverse direction (an attacker pre-registers through B before the victim signs up, a "pre-hijack"); email changes at B after linking; case and Unicode normalisation tricks (`Victim@Corp.com`, homoglyphs); and the plus-addressing or dot normalisation rules your matching logic applies.

**Fix**
- **The user key is `(iss, sub)`, never `email`.** Store a `federated_identities` table keyed on the issuer plus subject. The email is a mutable attribute, not an identifier.
- **Never auto-link on email alone.** Link a new provider only when:
  - the user is **already authenticated** to the existing account (an explicit "Connect Provider B" flow in settings, protected by CSRF/state and recent re-authentication), or
  - as a minimum fallback, `email_verified=true` **and** the issuer is on an allowlist of providers that are authoritative for that domain. For example, only a corporate IdP may claim `@corp.com`. Even then, send a confirmation link to the existing account's email before linking.
- **Reject or ignore `email_verified` from providers that don't enforce it.** If Provider B can't guarantee verification, the app never trusts its email for linking. Optionally, verify the email yourself with a one-time link before using it.
- On first sign-in from B with an email that already exists, show "An account with this email exists. Sign in with your original method to link." Do not create a silent merge or a duplicate.
- Notify the user by email and in-app whenever an identity is linked or unlinked, and let them review and remove linked identities.

---

## Path 2: Wildcard redirect URI

**Mechanism:** the authorization server accepts any `redirect_uri` under the app origin. The attacker crafts an authorize URL with `redirect_uri=https://app.example.com/some/path` where:
- that path contains an **open redirect** (`/logout?next=https://evil`), so the code or token is forwarded in the URL or `Referer`, or
- the page loads third-party scripts or images, so the code leaks through `Referer` or analytics, or
- the page renders user content or is vulnerable to XSS, so it can read `location`.

With implicit or hybrid flow the token is in the fragment and can be read directly. With the code flow and no PKCE, or with a confidential client whose code the attacker can replay through the victim's session (a code-injection style attack), the attacker gets the victim's session.

**Fix**
- **Register exact redirect URIs** (for example `https://app.example.com/auth/callback/a` and `/auth/callback/b`). Providers must do exact string matching, with no wildcards, path prefixes or query-string variance.
- Use a **separate callback per provider**, or bind the expected issuer in `state`. This prevents **IdP mix-up attacks**: validate that `iss` in the response, or the `iss` parameter from RFC 9207, matches the provider the flow was started with.
- Use the **authorization code flow with PKCE (S256)** for all clients. Disable implicit and hybrid flows.
- Use a **one-time, session-bound `state`** (CSRF protection) and **`nonce`**, and validate both.
- Fix any open redirects: allowlist the `next=` targets (relative paths only).
- Set `Referrer-Policy: no-referrer` (or `strict-origin`) on the callback, and keep the callback page free of third-party content.

---

## Token validation checklist (both providers)
- Validate the signature against the provider JWKS, plus `iss`, `aud` (equal to your client_id), `exp`, `iat`, `nonce` and `azp` where present.
- Use a per-provider configuration. Never accept an ID token from provider B against provider A's issuer.
- Keep short session lifetimes after federated login. Rotate the session ID at login.
- Require step-up (re-auth or MFA) for sensitive actions: linking providers, changing email, payout details.

## Remediation plan
| Priority | Action |
|---|---|
| Immediate | Disable auto-linking by email; change redirect URIs to exact matches; enable PKCE |
| Immediate | Block or ignore Provider B's email for linking until its verification guarantees are confirmed |
| Short term | Migrate the identity model to `(iss, sub)`, add an explicit authenticated linking flow with notifications |
| Short term | Fix open redirects, add iss/mix-up checks and a Referrer-Policy |
| Ongoing | Regression tests: an unverified email must not link; a non-registered redirect must be rejected; a mismatched iss must be rejected |

## Detection and response
- Query for accounts with more than one linked identity where the second link was created by automatic email matching, especially from Provider B. Also look for logins from new IdPs followed by changes to email, password or payment details.
- For suspicious links, remove the link, revoke sessions and refresh tokens, notify the affected users, and assess whether this is a reportable breach with security, legal and privacy colleagues.
- Search authorize or callback logs for unusual `redirect_uri` paths.

## Trade-offs
Explicit linking adds a little friction, because users must sign in with their original method once. That is the right trade for removing a critical ATO class. If the business needs seamless linking, restrict it to providers that are authoritative for a domain and add email-confirmation steps. Don't relax the rule to "any verified email".
