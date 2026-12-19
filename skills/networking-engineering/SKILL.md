---
name: networking-engineering
description: Design, secure and operate networked systems with explicit addressing, routing, transport, latency, availability, segmentation and failure behavior. Use when this discipline materially affects the task.
---

# Networking Engineering

## Purpose
Design, secure and operate networked systems with explicit addressing, routing, transport, latency, availability, segmentation and failure behavior.

## When to use
Use for enterprise networks, data centers, cloud networking, service connectivity, protocols, gateways and network troubleshooting.

## Required inputs and context
Inspect the system boundary, intended use, operating environment, existing design records, applicable codes and standards, stakeholders, interfaces, hazards, lifecycle constraints and available evidence. Identify what is known, assumed and unknown. Do not substitute generic software guidance for qualified domain engineering or local regulatory review.

## Workflow
1. Map endpoints, traffic flows, trust zones, availability domains, latency and throughput needs.
2. Choose topology, addressing, routing, transport and name-resolution strategies appropriate to scale and failure model.
3. Design segmentation, identity-aware access, encryption, firewall policy, egress controls and management-plane isolation.
4. Define MTU, DNS, NAT, load balancing, QoS, congestion and connection lifecycle behavior.
5. Plan redundancy, convergence, failover, capacity, observability and configuration management.
6. Test packet loss, latency, route failure, DNS failure, certificate expiry, overload and segmentation boundaries.
7. Maintain diagrams, configuration backups, change controls and incident runbooks.

## Decision guidance
- Network reachability is not application availability.
- Redundancy must be tested for convergence and common-mode failure.
- Do not expose management interfaces or unrestricted egress for convenience.
- Treat DNS, certificates and time synchronization as critical dependencies.

## Core practices
- **Must:** Implement protocols against the authoritative current specification, noting normative requirement keywords and updating or obsoleting documents.
- **Must:** Build security into every lifecycle stage: prepare the organisation, protect the software and its build, produce well-secured releases, and respond to vulnerabilities with root-cause fixes.
- **Must:** Use standard attribute names and units for traces, metrics and logs so telemetry can be correlated across services and tools.

## Verification and acceptance
- Flow and trust-zone diagrams; route and ACL review; capacity/latency measurements; failover tests; DNS/TLS checks; configuration backup and restore.

## Common failure modes
- Flat networks; permissive egress; single DNS dependency; MTU mismatch; route asymmetry; stale ACLs; no config backups; unbounded connection pools.

## Expected output
Network architecture, traffic-flow and trust-zone diagrams, addressing plan, policy set, capacity/failover tests and operational runbooks.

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
