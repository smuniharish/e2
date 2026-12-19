# Security policy

This repository contains engineering guidance and validation utilities. It is not itself a security certification or guarantee.

## Reporting a vulnerability

Do not publish credentials, private data or exploit details in a public issue. Contact the repository maintainer through the private security-reporting mechanism configured on the hosting platform. If no private reporting channel is configured, contact the maintainer directly and request a private channel.

## Scope

Report vulnerabilities in repository scripts, workflows, schemas or distribution artifacts. For a security issue in a third-party linked source, use that project's own reporting process.

## Safe use

- Review scripts before running them in sensitive environments.
- Run validation in a least-privileged environment.
- Do not provide secrets as evaluation fixtures.
- Treat downloaded skill content and external references as untrusted input.
