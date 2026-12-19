---
name: cryptography-engineering
description: Use cryptographic primitives and protocols safely to provide confidentiality, integrity, authenticity and key lifecycle protection. Use when this discipline materially affects the task.
---

# Cryptography Engineering

## Purpose
Use cryptographic primitives and protocols safely to provide confidentiality, integrity, authenticity and key lifecycle protection.

## When to use
Use for authentication, encryption, signatures, key management, secure channels, token design, password storage and data protection.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

## Workflow
1. Define security goals, adversary model, data lifecycle, protocol boundaries and applicable compliance constraints.
2. Prefer established, reviewed protocols and maintained cryptographic libraries; avoid custom algorithms.
3. Select algorithms and parameters from current authoritative guidance and platform support.
4. Design key generation, storage, access, rotation, revocation, backup, recovery and destruction.
5. Use correct nonce/IV, randomness, authentication, domain separation and certificate validation semantics.
6. Test downgrade, replay, key compromise, side-channel and failure behavior as relevant.
7. Obtain independent cryptographic review for novel protocols or high-impact use.

## Decision guidance
- Encryption is not a complete security design; key management and endpoint security are critical.
- Do not invent cryptographic constructions or reuse nonces where prohibited by the mode.
- Password hashing requires dedicated password-hashing schemes, not fast general-purpose hashes.
- Algorithm strength and compliance are time- and jurisdiction-dependent.

## Core practices
- **Must:** Use approved, current algorithms and key lengths through vetted libraries, and plan for algorithm and key transitions.
- **Must:** Build security into every lifecycle stage: prepare the organisation, protect the software and its build, produce well-secured releases, and respond to vulnerabilities with root-cause fixes.
- **Must:** Choose a verification level that fits the application's risk and turn its requirements into concrete, testable security checks.

## Verification and acceptance
- Protocol and primitive review; key lifecycle tests; randomness and nonce handling; certificate validation; downgrade/replay tests; independent expert review.

## Common failure modes
- Custom crypto; hard-coded keys; weak randomness; nonce reuse; disabled certificate checks; secrets in source; unsafe password hashing; no rotation or revocation.

## Expected output
Cryptographic design note, threat model, algorithm/parameter rationale, key-management lifecycle, tests and independent review record.

## Interaction with other skills
Combine with requirements, architecture, safety, security, quality, testing, reliability, lifecycle and human-factors disciplines as relevant. Resolve conflicts using `engineering-decisions`; treat applicable safety and regulatory requirements as hard constraints.

## Agent conduct and safety
- Never present an AI-generated design or calculation as approved professional engineering work.
- Do not change physical systems, production controls, protection settings or safety limits without authorization and qualified review.
- State assumptions, units, tolerances, boundary conditions, standards editions and model limitations.
- Distinguish analysis, simulation, verification, validation and certification.
- Escalate hazards, uncertainty and non-conformance to accountable domain specialists.

## Completion checklist
Report the design or analysis scope, applicable requirements, assumptions, calculations or tests actually performed, evidence, unresolved risks and required qualified approvals.
