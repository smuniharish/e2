# Memory, Persistence, Replication and Cluster in Redis

Freshness: written against the Redis Open Source documentation (8.x) and Valkey documentation; last reviewed 2026-12. Command availability is noted with the version that introduced it. The engine-neutral eviction policy and persistence summary tables are in `database-engineering` (`references/key-value-cache-and-vector-stores.md`, sections A2 and A3); this file covers operating them.

## 1. Memory

### Accounting
| Component | Where to see it | Notes |
|---|---|---|
| Dataset | `INFO memory` `used_memory_dataset` | Values plus per-key overhead |
| Overhead | `used_memory_overhead` | Dictionaries, expiry tables, replication backlog, client buffers |
| Allocator view vs OS view | `used_memory` vs `used_memory_rss`, `mem_fragmentation_ratio` | Ratio well above 1.5 suggests fragmentation; below 1 suggests swapping |
| Fork copy-on-write | `INFO persistence` `current_cow_size`, logs at end of save | Worst case approaches dataset size with heavy writes during save |
| Clients | `CLIENT LIST` `qbuf`, `omem`; `INFO clients` | Slow pub/sub or replica consumers grow output buffers |

`MEMORY DOCTOR` summarises issues; `MEMORY STATS` gives a breakdown; `MEMORY USAGE key SAMPLES 0` measures one key exactly.

### Sizing worksheet
1. Sample 1,000 keys of each type: `MEMORY USAGE` gives bytes per key including overhead.
2. Multiply by projected key counts; add 10-20 percent for overhead structures.
3. Add replication backlog (`repl-backlog-size`), client output buffer limits for the expected number of replicas and subscribers.
4. If RDB or AOF rewrite is enabled, leave headroom for copy-on-write; on Linux check `vm.overcommit_memory` (Redis warns at startup when it is 0) and disable transparent huge pages, which inflate copy-on-write and latency.
5. Set `maxmemory` to the result, below container or instance memory limits.

### Big keys and hot keys
- Find big keys without blocking: `redis-cli --bigkeys` (largest by element count per type) and `redis-cli --memkeys` (by memory); both use `SCAN`; run against a replica when possible.
- Hot keys: `redis-cli --hotkeys` needs an LFU `maxmemory-policy`; alternatively sample with client-side metrics.
- Remedies: split large hashes or sets by bucket (`user:42:events:{bucket}`), cap lists and streams, compress values in the client, replicate hot read-only keys under several names or use client-side caching (`CLIENT TRACKING`, 6.0+).
- Encoding: small hashes, sets, sorted sets and lists use compact encodings (listpack) up to thresholds (`hash-max-listpack-entries`, `hash-max-listpack-value` and similar); exceeding them converts to larger structures. Check with `OBJECT ENCODING key`.

### Eviction behaviour in practice
- Eviction is approximate: the server samples `maxmemory-samples` keys (default 5) per eviction; larger samples improve accuracy at CPU cost.
- `volatile-*` policies only evict keys with TTLs; if none qualify, writes fail as with `noeviction`.
- Watch `evicted_keys` rate and `keyspace_misses`; rising evictions with a falling hit ratio means the cache is undersized or the TTL set is wrong.
- Large frees block unless asynchronous: `UNLINK`, `FLUSHALL ASYNC`, and `lazyfree-lazy-eviction`, `lazyfree-lazy-expire`, `lazyfree-lazy-server-del`, `lazyfree-lazy-user-del`, `lazyfree-lazy-user-flush` and `replica-lazy-flush` (all default `no` in Redis Open Source 8.x, so enable them deliberately). Valkey 8.0 changed the lazyfree defaults to `yes`, so check the effective values with `CONFIG GET lazyfree*` when moving between the two.

### Fragmentation
- Causes: deleting or shrinking many values of mixed sizes; allocator cannot return pages.
- `activedefrag yes` (jemalloc builds) with `active-defrag-ignore-bytes`, `active-defrag-threshold-lower` and CPU limits relocates values incrementally.
- Severe cases: fail over to a replica that was loaded fresh, then restart the old primary.

## 2. Persistence operations
| Setting | Recommended starting point | Reason |
|---|---|---|
| `appendonly` | `yes` for data that must survive restart; default is `no` | AOF bounds loss to the fsync policy |
| `appendfsync` | `everysec` (default) | Up to about one second of writes lost on crash; `always` fsyncs every write at much higher latency cost |
| `aof-use-rdb-preamble` | `yes` (default) | Faster load after rewrite |
| `save` | Keep a schedule for backups, or disable on pure caches | RDB forks; frequency trades loss window against fork cost |
| `no-appendfsync-on-rewrite` | `no` unless latency during rewrites is unacceptable | `yes` can lose more data during rewrite |

Operations:
- Since 7.0 AOF is multi-part: a base file, incremental files and a manifest in `appenddirname`. Back up the whole directory, not one file.
- Check `INFO persistence`: `rdb_last_bgsave_status`, `aof_last_bgrewrite_status`, `aof_last_write_status`, `latest_fork_usec`, `aof_delayed_fsync`.
- Backups: copy RDB snapshots (`BGSAVE`, then copy the completed file) to off-host storage, encrypt, and test loading into an isolated instance. Redis Open Source 8.10 and later add a `BACKUP` command family (absent in 8.8); Valkey adds its own snapshot improvements; check documentation for your version before relying on these.
- Restore test: start an instance with the backup file, compare `DBSIZE` and sampled keys, record load time.

## 3. Replication and Sentinel

### Replication mechanics
- Replicas connect, perform a full sync (RDB transfer) or a partial resync from the replication backlog using replication ID and offset (`PSYNC`).
- Size `repl-backlog-size` to cover the longest expected disconnection at peak write rate (bytes per second times seconds); otherwise reconnects trigger full syncs that fork and transfer the whole dataset.
- Replicas are read-only by default (`replica-read-only yes`); reads may be stale.
- `WAIT numreplicas timeout` returns how many replicas acknowledged the write; it reduces but does not eliminate loss on failover.
- `min-replicas-to-write N` and `min-replicas-max-lag S` make a primary reject writes when fewer than N replicas are within S seconds, limiting the writes a partitioned primary can accept.

### Sentinel
- Run at least three Sentinel processes in independent failure domains. `sentinel monitor <name> <ip> <port> <quorum>`: quorum sentinels must agree the primary is down; a majority of sentinels must authorise the failover.
- Tune `down-after-milliseconds`, `failover-timeout` and `parallel-syncs`; use `replica-priority` to prefer or exclude replicas.
- Clients must discover the primary via Sentinel (`SENTINEL get-master-addr-by-name`) and reconnect on `+switch-master` events; hard-coded primary addresses defeat failover.
- Docker or NAT deployments need `sentinel announce-ip` / `replica-announce-ip` so advertised addresses are reachable.
- Test: kill the primary under load, measure detection plus promotion time, count lost writes by comparing a client-side sequence with what remains.

## 4. Redis Cluster

### Slots and keys
- 16384 hash slots; slot = CRC16(key) mod 16384; each primary owns a subset; replicas per primary provide failover.
- Hash tags: only the substring inside the first `{...}` is hashed, so `cart:{user:42}:items` and `cart:{user:42}:total` share a slot. Over-broad tags (`{global}`) concentrate load on one shard.
- `CLUSTER KEYSLOT key` and `CLUSTER COUNTKEYSINSLOT slot` check placement.
- Multi-key commands, `MULTI/EXEC`, Lua scripts and functions must touch keys in a single slot; otherwise the server returns `CROSSSLOT`. Scripts must declare keys in `KEYS` so the client routes correctly.
- Only database 0 exists in Cluster mode; `SELECT` other databases is not supported.

### Redirections and clients
- `MOVED slot host:port`: the slot permanently lives elsewhere; clients update their slot map.
- `ASK slot host:port`: the slot is migrating; send `ASKING` then the command to the target for this request only.
- Use a cluster-aware client that caches the slot map, follows redirections and refreshes topology on failures.

### Availability settings
- `cluster-node-timeout` controls failure detection; a primary is failed over when a majority of primaries agree it is unreachable.
- `cluster-require-full-coverage yes` (default) stops serving when any slot is uncovered; `no` keeps serving available slots.
- `cluster-allow-reads-when-down` permits reads while the cluster is in a fail state.
- Keep at least one replica per primary in a different failure domain; `cluster-migration-barrier` controls replica migration to orphaned primaries.

### Resharding and scaling
1. Add the new node: `redis-cli --cluster add-node new:6379 existing:6379` (add as replica with `--cluster-slave` / `--cluster-replica` options per version).
2. Move slots: `redis-cli --cluster reshard existing:6379` or `redis-cli --cluster rebalance existing:6379 --cluster-use-empty-masters`.
3. Monitor latency during migration: keys move with `MIGRATE`, which blocks for large keys; split big keys first.
4. Verify with `redis-cli --cluster check host:6379` and `CLUSTER INFO` (`cluster_state:ok`, `cluster_slots_ok:16384`).
5. Removing a node: move all its slots away, then `--cluster del-node`.
Valkey and recent Redis releases add improvements to slot migration; check the documentation for your version before relying on version-specific commands.
