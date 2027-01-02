# Federation review: account takeover paths and fixes

## Summary
The configuration has two independent takeover paths that can chain together. Both come from trusting something the app never verified. The first is the **email claim** from a provider that does not verify email. The second is the **redirect destination**, because the app accepts any path under a wildcard. Treat both as critical. Pause automatic linking right away, then fix the redirect registration and identity keying before re-enabling anything.

## Takeover paths

### Path 1: account linking on an unverified email (pre-hijack and direct takeover)
1. The victim has an account created through Provider A (verified email `victim@corp.com`).
2. The attacker signs up at Provider B using `victim@corp.com`. Provider B does not verify the address, so it issues an ID token with `email=victim@corp.com` and `email_verified` either false or missing.
3. The app looks up the local user by email, finds the victim, and links or logs in. **The attacker is now signed in as the victim.**

Variants to check:
- **Pre-account hijack.** If the attacker registers via Provider B *before* the victim ever signs up, the app creates a local account keyed on that email. When the victim later logs in with Provider A, the app links to the attacker's existing account. The attacker keeps a working login on an account the victim fills with data.
- **Email change at the IdP.** If the app re-links on each login, an attacker who changes their Provider B email to the victim's later gets the same result.
- **Recovery bypass.** Because linking skips MFA, this path also bypasses any MFA set up on the victim's account. Recovery and linking are authentication paths and must be at least as strong as login.

### Path 2: wildcard redirect URI (authorization code / token theft)
With `https://app.example.com/*` registered, the authorization server will send codes to **any path** on the host. An attacker crafts an authorize link with `redirect_uri=https://app.example.com/<attacker-influenced path>`. Useful landing points include:
- an open redirect (`/logout?next=`, `/go?url=`) that forwards the code in the URL or Referer to an attacker site;
- user-generated content or pages with third-party scripts or images that leak `Referer`/URL;
- any XSS-affected path that can read `location`.

The victim clicks the link, is already logged in at the IdP (often with no prompt), and the code leaks. If PKCE is missing, or the client is confidential but redeems any code it receives, the attacker injects the stolen code into their own session and logs in as the victim. Implicit or hybrid flows make this worse because tokens appear in the fragment directly.

### Chaining and mix-up
With two providers and no issuer check on the response, a code issued by one provider can be replayed against the other's callback (mix-up attack). Combined with a shared wildcard callback, the app cannot reliably tell which provider a response came from.

## Fixed federation configuration

### Identity keying and linking
- Key every external identity on the **(`iss`, `sub`)** pair in an `external_identities` table. **Never use email alone as the key.**
- **Disable automatic linking by email.** Only link a new provider identity to an existing account when *all* of these hold:
  - the user is already authenticated on the existing account in the current session (including MFA if enrolled), **or** completes a step-up confirmation sent to the account's verified email;
  - the new provider asserts `email_verified=true` **and** is on an allow-list of providers trusted to verify email. Provider B does not qualify, so its email claim is treated as display data only.
- On first login from an unknown (`iss`, `sub`) whose email matches an existing account, do not log in. Show "an account exists; sign in with your existing method to link."
- Notify the account's verified email whenever a new login method is linked, and let the user list and remove linked identities.
- Re-authenticate before unlinking or changing the primary email.

### Redirect URIs and protocol checks
- Register **exact** redirect URIs, one per provider, for example `https://app.example.com/auth/callback/provider-a` and `.../provider-b`. No wildcards and no prefix matching. Apply the same rule in every environment.
- Use the authorization code flow with **PKCE S256** for all clients, confidential ones included. Remove implicit and hybrid response types.
- Use a single-use `state` bound to the browser session. Send a fresh `nonce` and compare it with the ID token.
- Check `iss` in the authorization response (RFC 9207), and use per-provider callbacks to block mix-up. Store the expected provider in the session along with `state`.
- Validate the ID token: signature from that provider's JWKS with the algorithm pinned, exact `iss`, `aud` containing our client id (`azp` when there are several audiences), and `exp`/`iat` with small leeway.
- Remove open redirects on the app domain. Use `Referrer-Policy: no-referrer` or `strict-origin` on the callback and strip `code` from the URL right after redemption.
- Keep codes short-lived and single-use at the provider. Redeeming a code twice should revoke the tokens issued from it.

## Remediation and incident steps
1. **Now:** turn off email-based auto-linking, and narrow the redirect registration at both providers to the exact callbacks. Keep a tested break-glass admin login and try the change on a pilot group first, because federation changes can lock people out.
2. **Investigate:** find accounts linked to Provider B where the email was unverified or the link came after the original account. Also check logins where the linking identity's `iss` differs from the account's original one. Search logs for callbacks on unexpected paths. Treat confirmed cases as a security incident: revoke sessions and refresh tokens, unlink the attacker identity, notify the affected users and escalate to the incident and privacy owners.
3. **Harden:** add linked-identity change events, logins from newly linked providers, and `state`/`nonce`/`iss` validation failures to monitoring.

## Verification
- A Provider B login with `email_verified` false or missing, matching an existing email, does **not** sign in or link. The user is sent to the link-by-authentication flow.
- An authorization request with an unregistered path or an extra query or path suffix is rejected by the provider.
- A missing or wrong `code_verifier`, a reused code, a mismatched `state`/`nonce`/`iss`, or a wrong `aud` is each rejected.
- A code from Provider A sent to Provider B's callback is rejected.
- Linking sends a notification, and unlinking requires re-authentication.

Any trust decision about a new federation partner, especially whether it verifies email, should be approved by the identity owner and recorded.
