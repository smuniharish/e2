# Atomicity, Locks, Streams and Diagnostics in Redis

Freshness: written against the Redis Open Source documentation (8.x) and Valkey documentation; last reviewed 2026-12. The general caching patterns and stampede techniques are in `database-engineering` (`references/key-value-cache-and-vector-stores.md`, sections A4 and A5); this file covers Redis-specific implementation and limits.

## 1. Atomicity options
| Mechanism | Guarantees | Limits |
|---|---|---|
| Single command (`INCR`, `SET NX PX`, `HINCRBY`, `ZADD GT`, `GETDEL`, `LMOVE`) | Atomic and isolated | One key or command's semantics |
| `MULTI` ... `EXEC` | Queued commands run without interleaving | No rollback: a command failing at runtime does not undo earlier ones; cannot branch on values read inside |
| `WATCH` + `MULTI/EXEC` | Optimistic check-and-set; `EXEC` returns nil if a watched key changed | Retry loop under contention; round trips |
| Lua `EVAL` / `EVALSHA` | Script runs atomically; can read and branch | Blocks the server while running; `busy-reply-threshold` (formerly `lua-time-limit`) only enables `SCRIPT KILL`/`SHUTDOWN NOSAVE`, it does not stop the script |
| Functions (`FUNCTION LOAD`, `FCALL`, 7.0+) | Same atomicity as scripts; stored, named, replicated and persisted with the dataset | Library management and versioning |

Rules for scripts and functions:
- Pass every key through `KEYS` and every value through `ARGV`; never concatenate untrusted input into script source.
- Keep them O(small): no unbounded loops over collections.
- In Cluster, all keys must hash to one slot.
- Effects replication has been the default since 5.0 and the only mode since 7.0, which removed verbatim script replication: replicas receive the commands the script executed, so non-deterministic calls (time, random) are safe to use.

## 2. Cache implementation details
- Cache-aside read: `GET`; on miss, single-flight rebuild with `SET rebuild:<key> <token> NX PX 5000`; the winner loads from source and `SET <key> <value> EX <ttl + jitter>`; losers wait briefly and re-read or serve stale.
- Stale-while-revalidate: store value with a soft expiry field (hash with `v` and `soft_exp`) and a longer hard TTL; serve stale while one client refreshes.
- Probabilistic early refresh: refresh when `now - delta * beta * ln(rand()) >= expiry`, where `delta` is recompute time; store `delta` alongside the value.
- Negative caching: cache "not found" with a short TTL to absorb repeated misses.
- Invalidation: delete on write after the source commit, or version keys (`product:42:v17`) and bump a version pointer; delete-then-write races exist, so keep TTLs as a safety net.
- Client-side caching (`CLIENT TRACKING`, 6.0+) lets the server send invalidation messages for keys a client cached locally; plan for the memory used by the tracking table and for reconnection behaviour.

## 3. Distributed locks and their limits
Single-instance lock:
```text
SET lock:<resource> <unique-token> NX PX <lease-ms>
-- do work, renewing only if still the owner:
EVAL "if redis.call('GET',KEYS[1])==ARGV[1] then return redis.call('PEXPIRE',KEYS[1],ARGV[2]) else return 0 end" 1 lock:<resource> <token> <lease-ms>
-- release only if still the owner:
EVAL "if redis.call('GET',KEYS[1])==ARGV[1] then return redis.call('DEL',KEYS[1]) else return 0 end" 1 lock:<resource> <token>
```
Correctness limits:
- Asynchronous replication: the primary can grant a lock, crash before replicating it, and a promoted replica grants it again.
- Lease expiry: a holder paused by garbage collection, swapping or network delay can continue after its lease expired while another client holds the lock.
- Redlock (majority of independent primaries) addresses single-node failure but still relies on bounded clock drift and process pauses; its safety under these conditions is disputed (Kleppmann's analysis, linked from the Redis distributed locks page). Redis documentation also recommends fencing tokens.
- Use locks for efficiency (avoid duplicate work) where occasional double execution is tolerable. When mutual exclusion is a correctness requirement, issue a monotonically increasing fencing token (`INCR fence:<resource>`) with the lock and make the protected resource reject stale tokens, or use a consensus-backed coordinator (see `distributed-systems`).

## 4. Streams and consumer groups
| Operation | Command | Notes |
|---|---|---|
| Append with bounded length | `XADD s MAXLEN ~ 1000000 * f v` or `MINID ~ <id>` | `~` allows efficient approximate trimming |
| Create group | `XGROUP CREATE s g $ MKSTREAM` | `$` = only new entries; `0` = from the beginning |
| Read new messages | `XREADGROUP GROUP g c COUNT n BLOCK ms STREAMS s >` | Entries enter the consumer's pending entries list (PEL) |
| Acknowledge | `XACK s g id [id ...]` | Removes from PEL after successful processing |
| Inspect pending | `XPENDING s g - + 100` | Shows idle time and delivery count |
| Reclaim stuck | `XAUTOCLAIM s g c min-idle-ms 0-0 COUNT n` (6.2+) | Transfers idle messages to another consumer |
| Group lag | `XINFO GROUPS s` | `lag` and `pending` fields |

Design rules:
- Delivery is at-least-once: make processing idempotent (deduplicate by entry id or business key).
- After N deliveries (from `XPENDING` delivery count) move the entry to a dead-letter stream and `XACK` it.
- Trimming removes entries regardless of acknowledgement; size retention to the maximum consumer outage.
- Persistence and replication rules from the memory/persistence reference apply: stream entries acknowledged by `XADD` can be lost on failover with asynchronous replication.
- For long retention, replay by many independent consumers, or cross-system integration, compare with `kafka-engineering`.

## 5. Latency diagnostics
Procedure:
1. Establish client-side p50/p99 per command and the time window of spikes.
2. Baseline environment latency: `redis-cli --intrinsic-latency 100` on the server host; high values indicate virtualisation or CPU contention.
3. `SLOWLOG GET 50`: commands whose execution exceeded `slowlog-log-slower-than` (default 10000 microseconds; list length `slowlog-max-len`, default 128). Execution time only, excluding network and queueing.
4. Enable the latency monitor: `CONFIG SET latency-monitor-threshold 50` (milliseconds; default 0 disables it), then `LATENCY LATEST`, `LATENCY HISTORY fork`, `LATENCY DOCTOR`.
5. Check fork cost: `INFO persistence` `latest_fork_usec`; large datasets and transparent huge pages make forks slow.
6. Check expiry and eviction bursts: many keys expiring at once (synchronised TTLs) or eviction cycles; look at `expired_keys` and `evicted_keys` rates.
7. Check clients: `INFO clients` `blocked_clients`, `connected_clients`; `CLIENT LIST` for large `omem` or many new connections (connection storms from pools without reuse).
8. Check network and CPU: `INFO stats` `instantaneous_ops_per_sec`, `total_net_input_bytes`; `INFO cpu`; I/O threads configuration for high connection counts.
9. Look for blocking commands in code: `KEYS`, `FLUSHALL` without `ASYNC`, `DEL` of large keys, `SMEMBERS`/`HGETALL`/`LRANGE 0 -1` on big collections, `SORT`, long Lua scripts, `DEBUG`.

| Symptom | Likely cause | Fix |
|---|---|---|
| Periodic spikes every N minutes | RDB save or AOF rewrite fork | Schedule saves on replicas, reduce dataset per node, disable THP |
| Spikes coinciding with deploys | Connection storm, cold caches | Connection pool warm-up, jittered rollouts |
| Single slow command type | O(N) command on large key | Bounded reads, split keys, `UNLINK` |
| Latency grows with throughput | CPU saturation of main thread | Pipeline, shard with Cluster, enable I/O threads, move heavy reads to replicas |
| Gradual increase with memory | Swapping or fragmentation | Check `used_memory_rss`, swap usage, defrag, resize |

`MONITOR` streams every command and significantly reduces throughput; use only briefly on non-critical instances.

## 6. Security hardening checklist
- Network: bind to private interfaces; security groups or firewall allow only application hosts; never expose port 6379 or the cluster bus port to the internet.
- `protected-mode yes` (default since 3.2.0) only guards against accidental exposure when no authentication is configured.
- ACLs (6.0+):
```text
ACL SETUSER default off
ACL SETUSER app on >{secret-from-manager} ~app:* &app:* +@read +@write +@stream -@dangerous
ACL SETUSER ops on >{secret-from-manager} ~* +@all -FLUSHALL -FLUSHDB
ACL SAVE
```
  Store secrets in a secrets manager; `ACL LOG` shows denied commands and failed authentications.
- `@dangerous` category includes commands such as `FLUSHALL`, `CONFIG`, `DEBUG`, `KEYS`, `SHUTDOWN`, `MONITOR`; prefer ACLs over `rename-command`, which is supported but obscures commands rather than authorising them.
- `enable-debug-command no` and `enable-module-command no` (defaults in recent versions) unless explicitly needed.
- TLS: `tls-port`, `tls-cert-file`, `tls-key-file`, `tls-ca-cert-file`, `tls-auth-clients`, `tls-replication yes`, `tls-cluster yes`.
- Data protection: Redis does not encrypt data at rest itself; rely on disk encryption and encrypt backups; avoid storing sensitive personal data in cache keys or names.
