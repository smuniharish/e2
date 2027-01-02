---
name: cryptography-engineering
description: Use cryptographic primitives and protocols safely to provide confidentiality, integrity, authenticity and key lifecycle protection, covering algorithm and parameter selection, authenticated encryption, signatures, key management, password hashing, TLS configuration and randomness. Use when this discipline materially affects the task, such as encrypting data, signing tokens, storing passwords, configuring TLS or designing key rotation.
---

# Cryptography Engineering

## Purpose
Use cryptographic primitives and protocols safely to provide confidentiality, integrity, authenticity and key lifecycle protection. Most cryptographic failures come from misuse of sound primitives (wrong mode, reused nonces, unauthenticated encryption, poor key handling), so this skill emphasises high-level, misuse-resistant APIs and disciplined key management.

## When to use
Use for authentication, encryption, signatures, key management, secure channels, token design, password storage and data protection. Typical triggers: encrypting fields or files, envelope encryption with a KMS, signing webhooks or tokens, choosing TLS settings, generating tokens or identifiers, migrating algorithms, planning for post-quantum transition.

## Scope and non-goals
Covers selection and correct use of primitives, protocols and parameters, key lifecycle, randomness and TLS configuration. Storage and distribution of application secrets is `secrets-management`; login and token flows are `identity-access-management`; certificate and platform configuration in cloud environments is `cloud-security`. Designing new cryptographic algorithms or protocols is out of scope and requires qualified cryptographers.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

Cryptography-specific inputs: security goal per data flow (confidentiality, integrity, authenticity, non-repudiation), adversary capabilities, data lifetime (how long secrecy must hold), compliance constraints (for example FIPS-validated modules), available libraries and KMS/HSM, performance budget, and interoperability partners.

## Key concepts
- **AEAD**: authenticated encryption with associated data (AES-GCM, ChaCha20-Poly1305, AES-GCM-SIV). Provides confidentiality and integrity in one primitive; associated data binds context (record id, tenant) without encrypting it.
- **Nonce/IV**: per-message value; for GCM and ChaCha20-Poly1305 it must never repeat under the same key. Misuse-resistant modes (AES-GCM-SIV) limit damage from repetition.
- **MAC**: keyed integrity check (HMAC-SHA-256). Compare in constant time.
- **Digital signature**: authenticity and integrity verifiable by anyone with the public key (Ed25519, ECDSA P-256, RSA-PSS).
- **Key agreement**: derive shared secrets (X25519, ECDH P-256) followed by a KDF (HKDF).
- **KDF**: derive keys from key material (HKDF) or from passwords (Argon2id, scrypt, PBKDF2); never use a bare hash as a KDF.
- **Envelope encryption**: data encrypted with a data key; the data key encrypted by a key-encryption key held in a KMS or HSM.
- **Crypto agility**: ability to change algorithms and keys without redesign, using versioned ciphertext formats and key identifiers.
- **CSPRNG**: operating-system-backed cryptographically secure random generator; the only acceptable source for keys, nonces, salts and tokens.
- **Post-quantum transition**: standardised lattice-based key encapsulation and signatures exist; long-lived confidentiality ("harvest now, decrypt later") is the first driver for hybrid key exchange.

## Workflow
1. Define security goals, adversary model, data lifecycle, protocol boundaries and applicable compliance constraints.
2. Prefer established, reviewed protocols and maintained cryptographic libraries; avoid custom algorithms. Use TLS for transport, platform KMS for keys, and high-level library APIs (AEAD constructions, signature helpers) rather than raw block ciphers.
3. Select algorithms and parameters from current authoritative guidance and platform support; record them in a cryptographic inventory with the rationale (see the reference).
4. Design key generation, storage, access, rotation, revocation, backup, recovery and destruction. Separate keys by purpose and, where useful, by tenant; never reuse one key for encryption and signing.
5. Use correct nonce/IV, randomness, authentication, domain separation and certificate validation semantics. Bind context with associated data and include algorithm and key version in ciphertext metadata.
6. Configure TLS: TLS 1.3 preferred, TLS 1.2 only with forward-secret AEAD suites, certificate validation always on, HSTS for web, automated certificate renewal and monitoring of expiry.
7. Store passwords with dedicated password hashing (Argon2id preferred) at calibrated parameters; never encrypt passwords unless an integration genuinely requires the plaintext.
8. Implement constant-time comparisons for MACs, tokens and signatures; avoid branching on secret data in custom code.
9. Test downgrade, replay, key compromise, side-channel and failure behavior as relevant, including tampered ciphertext, wrong associated data, wrong key version, expired certificates and rotation in progress.
10. Plan migration: version formats, dual-read during rotation, re-encryption jobs, and a post-quantum readiness assessment for data with long confidentiality lifetimes.
11. Obtain independent cryptographic review for novel protocols or high-impact use.

## Decision guidance
- Encryption is not a complete security design; key management and endpoint security are critical.
- Do not invent cryptographic constructions or reuse nonces where prohibited by the mode.
- Password hashing requires dedicated password-hashing schemes, not fast general-purpose hashes.
- Algorithm strength and compliance are time- and jurisdiction-dependent.

| Need | Default choice | Alternatives | Avoid |
|---|---|---|---|
| Symmetric encryption | AES-256-GCM with random 96-bit nonce | ChaCha20-Poly1305 (no AES hardware), XChaCha20-Poly1305 (random nonces at high volume), AES-GCM-SIV (nonce misuse resistance) | ECB, CBC without MAC, unauthenticated CTR |
| Message integrity with shared key | HMAC-SHA-256 | KMAC, BLAKE2b keyed | Plain hash of key concatenated with message |
| Signatures | Ed25519 | ECDSA P-256 (compliance), RSA-PSS 3072+ | RSA PKCS#1 v1.5 for new designs, DSA |
| Key agreement | X25519 + HKDF | ECDH P-256 + HKDF; hybrid with ML-KEM where supported | Static RSA key transport |
| Hashing | SHA-256 / SHA-512 | SHA-3, BLAKE2 | MD5, SHA-1 for security purposes |
| Password storage | Argon2id | scrypt, bcrypt (legacy), PBKDF2-HMAC-SHA-256 (FIPS) | Any fast hash, encryption |
| Tokens and ids | 128+ bits from CSPRNG | UUIDv4 for non-secret ids | Time-based or sequential values as secrets |
| Data at rest in cloud | KMS envelope encryption | Client-side encryption for sensitive fields | Keys stored beside data |

All classical public-key choices in this table (RSA, ECDSA, EdDSA, ECDH, X25519) are quantum-vulnerable. US federal guidance deprecates them after 2030 and disallows them after 2035, so new designs need algorithm agility and a post-quantum migration path; see [crypto selection](references/crypto-selection.md).

Where to encrypt: transport (always), storage layer (default managed encryption), application-level field encryption when operators or database administrators must not see the data, or when per-tenant keys enable crypto-shredding.

## Core practices
- **Must:** Use approved, current algorithms and key lengths through vetted libraries, and plan for algorithm and key transitions.
- **Must:** Build security into every lifecycle stage: prepare the organisation, protect the software and its build, produce well-secured releases, and respond to vulnerabilities with root-cause fixes.
- **Must:** Choose a verification level that fits the application's risk and turn its requirements into concrete, testable security checks.
- **Consider:** Start TLS endpoints from a maintained, versioned server configuration profile chosen for the client population (modern TLS 1.3-only or intermediate TLS 1.2 and 1.3), then re-check it when the profile or the TLS library changes.

## Implementation patterns
AEAD with Python `cryptography` (versioned format, associated data):
```python
import os
from cryptography.hazmat.primitives.ciphers.aead import AESGCM

VERSION = b"\x01"

def encrypt(key: bytes, plaintext: bytes, context: bytes) -> bytes:
    nonce = os.urandom(12)
    return VERSION + nonce + AESGCM(key).encrypt(nonce, plaintext, VERSION + context)

def decrypt(key: bytes, blob: bytes, context: bytes) -> bytes:
    version, nonce, ct = blob[:1], blob[1:13], blob[13:]
    if version != VERSION:
        raise ValueError("unsupported version")
    return AESGCM(key).decrypt(nonce, ct, version + context)  # raises InvalidTag on tampering
```
Constant-time comparison of a webhook signature:
```python
import hmac, hashlib
expected = hmac.new(secret, body, hashlib.sha256).hexdigest()
if not hmac.compare_digest(expected, received_signature):
    raise PermissionError("bad signature")
```
Secure random tokens:
```python
import secrets
token = secrets.token_urlsafe(32)   # 256 bits
```
```javascript
import { randomBytes } from "node:crypto";
const token = randomBytes(32).toString("base64url");
```

## Verification and acceptance
- Protocol and primitive review; key lifecycle tests; randomness and nonce handling; certificate validation; downgrade/replay tests; independent expert review.
- Cryptographic inventory lists every algorithm, mode, key size, library, key location and owner, with no deprecated entries lacking a migration plan.
- Tests prove tampered ciphertext, wrong associated data and wrong key version fail closed.
- Rotation rehearsal: new key used for writes, old ciphertext still decrypts, re-encryption completes, old key retired.
- TLS scan of every endpoint shows only approved protocol versions and suites and a valid chain.
- Secret scanning finds no keys in code, images or logs.

## Common failure modes
- Custom crypto; hard-coded keys; weak randomness; nonce reuse; disabled certificate checks; secrets in source; unsafe password hashing; no rotation or revocation.
- **Counter or timestamp nonces reset after restart** -> GCM nonce reuse reveals plaintext relationships and the authentication key. Fix: random nonces with key rotation before volume limits, or a nonce-misuse-resistant mode.
- **Encrypt-only (CBC/CTR) without MAC** -> padding oracle or bit-flipping attacks.
- **Same key for many purposes** -> cross-protocol attacks. Fix: derive purpose-specific keys with HKDF labels.
- **No version in ciphertext** -> rotation impossible without downtime.
- **JWT signed with weak HMAC secret** -> offline brute force. Fix: 256-bit random secrets or asymmetric signatures.

## Failure handling and approvals
- Suspected key compromise: disable the key for new operations, rotate to a new key, re-encrypt or re-sign affected data, revoke dependent certificates and tokens, and hand the exposure-window assessment to `security-incident-response`. Data already decrypted or signatures already accepted cannot be recalled.
- Failed rotation or re-encryption job: keep the old key enabled for reads, make the job resumable and idempotent by recording the key version per record, and do not schedule old-key deletion until a full scan shows no record still needs it.
- Irreversible actions: scheduling KMS key deletion, crypto-shredding, destroying HSM key material and revoking a CA or intermediate certificate are permanent; they require a named key owner's approval, a confirmed backup or re-encryption check, and a record in the cryptographic inventory.
- TLS or certificate change breaks clients: roll back to the previous known-good configuration, then widen compatibility deliberately (for example temporarily re-enable a TLS 1.2 suite) with the security owner's acceptance and an expiry date, never by disabling certificate validation.
- Qualified review: novel protocols, custom constructions, FIPS or other compliance claims, and post-quantum migration plans need sign-off by a qualified cryptographer or the security architecture owner; the agent provides analysis, not approval.

## Specialist routing
| Task signal | Skill |
|---|---|
| Storing or rotating application secrets and API keys | `secrets-management` |
| Login, password policy, tokens and federation | `identity-access-management` |
| Cloud KMS, certificate services and platform encryption settings | `cloud-security` |
| Overall security lifecycle and verification level | `security-engineering` |

## Expected output
Cryptographic design note, threat model, algorithm/parameter rationale, key-management lifecycle, tests and independent review record.

## Interaction with other skills
Combine with requirements, architecture, safety, security, quality, testing, reliability, lifecycle and human-factors disciplines as relevant. Resolve conflicts using `engineering-decisions`; treat applicable safety and regulatory requirements as hard constraints.

## Reference files
- [Algorithm, key management and TLS reference](references/crypto-selection.md) - parameter tables, AEAD nonce limits, key lifecycle procedures, password hashing parameters, TLS configuration, randomness sources, common misuse catalogue and post-quantum notes.

## Agent conduct and safety
- Never present an AI-generated design or calculation as approved professional engineering work.
- Do not change physical systems, production controls, protection settings or safety limits without authorization and qualified review.
- State assumptions, units, tolerances, boundary conditions, standards editions and model limitations.
- Distinguish analysis, simulation, verification, validation and certification.
- Escalate hazards, uncertainty and non-conformance to accountable domain specialists.

## Completion checklist
Report the design or analysis scope, applicable requirements, assumptions, calculations or tests actually performed, evidence, unresolved risks and required qualified approvals.
- [ ] Security goals and data lifetimes defined per flow.
- [ ] Algorithms and parameters chosen from current guidance and recorded in the inventory.
- [ ] AEAD used with correct nonce handling and associated data.
- [ ] Keys generated by CSPRNG or KMS, separated by purpose, with rotation and destruction procedures.
- [ ] Password storage uses calibrated memory-hard hashing.
- [ ] TLS configuration scanned and certificate validation enforced.
- [ ] Constant-time comparisons for secrets.
- [ ] Failure-mode and rotation tests executed.
- [ ] Independent review obtained where required.
