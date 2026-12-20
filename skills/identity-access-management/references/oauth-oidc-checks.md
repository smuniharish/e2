# OAuth 2.0 and OIDC implementation checks

Use these checklists when building or reviewing a client, an authorization server configuration, or a resource server. They reflect current best practice for OAuth 2.0 security (including the deprecation of implicit and password grants). Freshness: verify against current OAuth 2.0 security best current practice and your identity provider documentation; last reviewed 2026-12.

## 1. Client checklist (relying party)
### Flow selection
- [ ] Uses authorization code flow with PKCE (`S256`) for every user-facing client, including confidential web clients.
- [ ] Does not use the implicit grant or the resource owner password credentials grant.
- [ ] Services use client credentials; input-constrained devices use the device authorization grant.

### Authorization request
- [ ] `redirect_uri` is one of a small set of pre-registered, exact URIs (no wildcards, no open paths).
- [ ] `state` is an unguessable, single-use value bound to the user agent session, or PKCE is relied upon for CSRF after confirming the authorization server enforces it.
- [ ] For OIDC, a fresh `nonce` is sent and later compared with the ID token `nonce` claim.
- [ ] Requests only the scopes needed now; incremental consent for more.
- [ ] When the client talks to multiple authorization servers, it validates the `iss` parameter in the authorization response (or uses distinct redirect URIs per server) to prevent mix-up attacks.

### Token exchange
- [ ] Confidential clients authenticate with `private_key_jwt` or mutual TLS where supported; shared client secrets, if used, are stored in a secret manager and rotated.
- [ ] Sends `code_verifier`; handles `invalid_grant` without retry loops.
- [ ] Token endpoint calls use TLS with certificate validation.

### ID token validation (OIDC)
- [ ] Signature verified with keys from the provider's JWKS; algorithm pinned to the expected value.
- [ ] `iss` equals the expected issuer exactly; `aud` contains this client id (and `azp` checked if multiple audiences).
- [ ] `exp`, `iat` checked with small leeway; `nonce` matches.
- [ ] User identity keyed on (`iss`, `sub`), never on email alone; email used for linking only if the provider asserts it as verified and linking policy allows.

### Token storage and use
- [ ] Browser apps: tokens kept server-side by a backend-for-frontend, or in memory only; never in `localStorage` for high-value apps.
- [ ] Native apps: tokens in OS secure storage; redirect via system browser, not embedded web views.
- [ ] Access tokens sent only to their intended resource servers; never in URLs.
- [ ] Logout clears local session, revokes refresh token at the authorization server, and uses provider logout where single sign-out is required.

## 2. Authorization server configuration checklist
- [ ] PKCE required for all public clients and enabled for confidential clients.
- [ ] Exact redirect URI matching; loopback redirects for native apps allow variable port only per the native-app guidance.
- [ ] Authorization codes single-use, short-lived (typically under 1 minute to a few minutes); reuse triggers revocation of tokens issued from that code.
- [ ] Access token lifetime short (minutes); audience-restricted to specific resource servers.
- [ ] Refresh tokens for public clients rotated on every use with reuse detection, or sender-constrained (DPoP or mTLS); absolute lifetime and idle expiry configured.
- [ ] Refresh tokens revoked on logout, password change, MFA reset and account disablement.
- [ ] Signing keys rotated with overlap; old keys stay in JWKS until all tokens signed with them expire.
- [ ] Consent screens show the client's verified identity and requested scopes; dynamic client registration restricted if enabled.
- [ ] No open redirectors on the authorization server or client domains.
- [ ] Rate limits on token, authorization and device endpoints.

## 3. Resource server checklist
- [ ] Every request requires a token unless the endpoint is explicitly public.
- [ ] JWT access tokens: signature with pinned algorithm; `iss`, `aud`, `exp`, `nbf` validated; token type checked where the issuer sets `typ: at+jwt`.
- [ ] Opaque tokens: validated via introspection with caching bounded by acceptable revocation latency.
- [ ] Scopes mapped to operations and enforced; object-level authorization still performed in the service.
- [ ] JWKS fetched only from configured URL; cache refreshed on unknown `kid`, with rate limiting of refreshes.
- [ ] Sender-constrained tokens: DPoP proof or client certificate binding verified when required.
- [ ] Tokens never logged; logs record subject and client id only.

## 4. Token lifetime guidance
| Token | Typical lifetime | Notes |
|---|---|---|
| Authorization code | seconds to a few minutes | single use |
| Access token (high-value API) | 5-15 minutes | shorter limits revocation gap |
| Access token (general) | up to about 60 minutes | balance with refresh load |
| Refresh token (rotated, public client) | idle expiry hours to days; absolute expiry days to weeks | reuse detection mandatory |
| Refresh token (confidential client) | longer acceptable | revoke on security events |
| ID token | short; used once at login | not for API access |
| Session cookie (app session) | idle 15-30 min for sensitive apps; absolute 8-24 h | re-authenticate for sensitive actions |
These are typical ranges, not requirements; set them from risk and user experience and document the rationale.

## 5. Common misconfigurations and their effect
| Misconfiguration | Effect |
|---|---|
| Wildcard redirect URIs | Codes delivered to attacker-controlled paths or subdomains |
| Missing `state`/PKCE | Login CSRF and code injection |
| Accepting tokens for any audience | Token from one API replayed to another |
| Trusting unverified `email` claim for account linking | Account takeover via another IdP |
| Long-lived non-rotating refresh tokens in SPAs | Stolen token grants long-term access |
| Client secret embedded in mobile or SPA code | Secret is public; client must be treated as public |
| Embedded web view for login in native apps | Credential phishing and loss of SSO |
| Using OAuth access tokens as proof of authentication without OIDC | Impersonation via tokens issued to other clients |

## 6. Workload and service identity checks
- [ ] Each service has its own identity; no shared credentials across services.
- [ ] Credentials are short-lived and issued by the platform (workload identity, mTLS certificates from an internal CA, OIDC federation for CI).
- [ ] Permissions per identity are minimal and reviewed; unused permissions removed.
- [ ] Service-to-service calls verify the caller identity, not just network location.
- [ ] CI federation trust conditions pin repository, branch or environment claims so other repositories cannot assume the role.
