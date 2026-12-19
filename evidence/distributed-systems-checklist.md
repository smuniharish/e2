# Distributed Systems Checklist

# Distributed systems correctness checklist

- What are the state invariants and who owns each piece of state?
- What consistency and ordering does each consumer require?
- What happens on timeout, process crash, network partition, duplicate, reordering and delayed message?
- Are retries bounded, jittered and safe?
- Are operations idempotent or deduplicated? What is the deduplication retention horizon?
- Are leases protected by fencing tokens where stale actors could write?
- What clocks are used? Is wall-clock synchronization an assumption?
- What is the backpressure and overload policy?
- How are schema changes rolled out across mixed versions?
- How is acknowledged state recovered after failover?
- Which fault-injection and history-checking tests validate the claims?

Do not claim “exactly once” without defining the boundary, failure model and observable semantics. Consult Jepsen analyses for tested product/version evidence, not blanket guarantees.
