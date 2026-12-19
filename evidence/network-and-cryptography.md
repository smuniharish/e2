# Network and cryptography engineering notes

## Networking

Design from traffic flows, trust zones, availability domains, latency, throughput and failure assumptions. Include DNS, time synchronization, certificates, routing convergence, MTU, connection pools, load balancing and egress policy. Network reachability alone does not establish application health. Test partial failures and management-plane isolation.

Use the IETF RFC Editor to identify protocol specifications and their status. An RFC can be informational, experimental, historic or standards track; do not assume every RFC is a normative standard.

## Cryptography

Use established, reviewed protocols and maintained libraries. Define security goals and adversary model before selecting primitives. Key generation, storage, access, rotation, revocation, backup and destruction are part of the cryptographic system. Nonce/IV requirements, randomness, certificate validation, downgrade behavior and replay protection must match the selected protocol and mode.

Do not invent cryptographic algorithms or protocols. High-impact or novel cryptographic designs require independent expert review. Consult current NIST guidance and applicable validation requirements; algorithm suitability changes over time.
