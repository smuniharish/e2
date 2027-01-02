# Coordination and failure handling

## 1. Retries

Rules:
- Retry only failures that are plausibly transient: timeouts, connection resets, 429, 503, 502, 504, and explicitly retryable error codes.
- Retry only idempotent or deduplicated operations.
- Retry at one layer. If the client, service A and service B each make up to 3 attempts on the next hop, service C can see 27 attempts per user request.
- Use exponential backoff with jitter. Full jitter: `sleep = uniform(0, min(cap, base * 2^attempt))`. Decorrelated jitter: `sleep = min(cap, uniform(base, previous_sleep * 3))`. Both avoid synchronized retry waves.
- Respect server hints (`Retry-After`).
- Stop when the deadline is exhausted, not after a fixed count alone.

Retry budget (token bucket per client process):
```text
on each successful or first-attempt request: tokens = min(max_tokens, tokens + ratio)   # e.g. ratio = 0.1
on each retry: if tokens >= 1: tokens -= 1; allow retry   else: fail fast
```
With ratio 0.1, retries cannot exceed about 10 percent of request volume, so an outage of the dependency does not multiply its load.

## 2. Timeouts and deadline propagation

- Every outbound call has a timeout. Connection timeout is short; request timeout derives from the remaining budget.
- Propagate the absolute deadline (or remaining time) in request metadata. gRPC propagates deadlines natively when the context is passed through; for HTTP, use an agreed header carrying remaining milliseconds or an absolute timestamp and convert to a local monotonic deadline on receipt.
- Subtract a margin for local processing and network before calling downstream.
- When the deadline passes, cancel in-flight downstream calls and stop work; return a timeout error quickly.
- Set server-side request timeouts too, so abandoned requests do not occupy workers.

Budget example: edge timeout 2000 ms. Gateway spends 50 ms, passes 1900 ms. Service A spends 100 ms locally, keeps 100 ms margin, gives B a 1700 ms deadline. B's database call gets min(its own cap 500 ms, remaining). Retries happen only if the remaining budget allows a full attempt.

## 3. Circuit breakers, bulkheads and load shedding

| Mechanism | Purpose | Settings to choose |
|---|---|---|
| Circuit breaker | Stop calling a failing dependency; fail fast and let it recover | Failure-rate threshold over a minimum request volume, open duration, half-open probe count |
| Bulkhead | Isolate resources per dependency or tenant so one cannot exhaust all | Separate pools or concurrency limits per dependency/tenant |
| Load shedding | Reject excess work early when overloaded | Queue time or concurrency threshold; priority classes; return 503/429 with Retry-After |
| Adaptive concurrency limit | Discover safe concurrency from latency signals | Algorithm and bounds; use a library rather than hand-rolling |
| Graceful degradation | Serve reduced functionality (cached data, disable recommendations) | Which features are non-critical; how users are informed |

Shed by priority: keep health checks, critical user journeys and in-progress multi-step operations; drop batch, prefetch and analytics work first.

## 4. Backpressure across services

- Pull-based consumers (consumer fetches when ready) give natural backpressure; push-based systems need explicit flow control or rejection.
- Bound broker consumer prefetch so a slow consumer does not hoard messages.
- Monitor queue age (oldest message), not only depth; age maps directly to user-visible delay.
- When producers cannot slow down (external users), shed or buffer durably with explicit limits and alerts.

## 5. Consensus and quorums

- Raft roles: leader (handles client writes, replicates log entries), followers (replicate, vote), candidates (during elections). Terms increase monotonically; a node votes at most once per term; a leader needs votes from a majority; an entry is committed once stored on a majority.
- Paxos roles: proposers, acceptors, learners; Multi-Paxos with a stable leader behaves similarly to Raft in practice.
- Cluster sizing: N nodes tolerate floor((N-1)/2) failures. 3 nodes tolerate 1; 5 tolerate 2. Even sizes add cost without extra tolerance.
- Place members across failure domains (zones); a majority must remain reachable after losing any one domain.
- Write latency is bounded below by the round trip to the fastest majority; cross-region quorums cost cross-region latency on every write.
- Membership changes must use the protocol's reconfiguration procedure; never edit membership by hand on a running cluster.
- Use an existing implementation (etcd, ZooKeeper, Consul, or a database with built-in consensus replication) rather than implementing consensus.

## 6. Leader election, leases and fencing

1. Candidate acquires a lease (key with TTL) in a consensus-backed store; the store returns a monotonically increasing revision or token.
2. Leader renews the lease well before expiry (for example at one third of TTL) and steps down if renewal fails or its local monotonic timer says the lease may have expired.
3. Every write to the protected resource includes the token; the resource stores the highest token seen and rejects lower ones.
4. Followers wait for lease expiry plus a safety margin before taking over.
5. Leader work is designed to be safe if two leaders briefly overlap (idempotent, fenced).

A lease without fencing is unsafe: a process paused by GC or a VM stall can resume believing it is still leader.

## 7. Failure detection

- Heartbeat with timeout: simple; timeout trades detection speed against false positives during pauses or network jitter.
- Phi-accrual and similar adaptive detectors: estimate suspicion from heartbeat arrival history; fewer false positives under variable latency.
- Gossip-based membership: scalable dissemination of suspicion; needs indirect probes to avoid false accusations.
- Act on suspicion carefully: failover of a stateful leader must be fenced; restarting healthy-but-slow nodes can cause cascading failure.
- Distinguish liveness (process can make progress) from readiness (can serve traffic now); orchestrators should restart only on liveness failure.

## 8. Clocks

| Need | Use | Avoid |
|---|---|---|
| Measure elapsed time, timeouts | Monotonic clock | Wall clock (jumps on NTP adjustment, leap handling) |
| Order events on one node | Monotonic counter or log sequence number | Timestamps with coarse resolution |
| Order causally related events across nodes | Lamport clocks or vector clocks; hybrid logical clocks for human-readable timestamps with causal order | Comparing wall-clock timestamps from different nodes |
| Expiry across nodes (leases, tokens) | Generous margins larger than maximum expected skew; fencing | Assuming skew is zero |
| Audit and display | Wall clock in UTC with recorded source | Using it for correctness decisions |

Monitor clock offset on all nodes and alert when it exceeds the margin assumed in lease and token designs.

## 9. Fault-injection test plan template

| Fault | How to inject | Expected behaviour | Invariant checked |
|---|---|---|---|
| Network partition isolating leader | Firewall rules or a network fault tool in a test cluster | New leader elected within the expected time; old leader fenced | No acknowledged write lost; no conflicting writes accepted |
| Process pause | SIGSTOP for longer than lease TTL, then SIGCONT | Paused leader's writes rejected after resume | Fencing works |
| Crash and restart mid-operation | Kill at injected points (after commit, before ack) | Operation completes once after recovery | Exactly one effect |
| Message duplication | Broker redelivery or a test proxy that duplicates | Consumers deduplicate | Effects counted once |
| Message reordering | Test proxy that delays selected messages | Version checks ignore stale updates | Final state matches latest version |
| Slow dependency | Latency injection proxy | Timeouts fire, breaker opens, fallback served | Latency SLO for degraded mode met |
| Clock skew | Shift one node's clock in a test environment | No correctness change | Lease and ordering invariants |
| Zone loss | Drain or block a zone | Capacity in remaining zones handles load | Availability target met |
| Dependency error storm | Return 503 at high rate | Retry budget caps extra load; shed gracefully | Dependency load within budget |

Record operation histories (invocation, completion, result, client, timestamps) during these tests and check them against the consistency contract, using a linearizability checker for linearizable components.
