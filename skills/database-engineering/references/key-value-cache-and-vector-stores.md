# Key-Value, Cache and Vector Stores

Freshness: commands and parameters below follow current Redis documentation and pgvector 1.0; Redis-compatible forks and older pgvector releases differ, so check current product documentation for the installed versions; last reviewed 2026-12.

## Part A. Key-value stores and caches

### A1. Data structures (Redis-style) and typical uses
| Structure | Core commands | Use |
|---|---|---|
| String | `SET`, `GET`, `INCR`, `SET key value EX 60 NX` | Cached blobs, counters, simple locks |
| Hash | `HSET`, `HGET`, `HINCRBY` | Objects with fields updated independently |
| List | `LPUSH`, `RPOP`, `LRANGE`, blocking `BRPOP` | Simple queues, recent-items lists (trim with `LTRIM`) |
| Set | `SADD`, `SISMEMBER`, `SINTER` | Membership, tags, unique visitors (exact) |
| Sorted set | `ZADD`, `ZRANGE ... WITHSCORES`, `ZREMRANGEBYSCORE` | Leaderboards, priority queues, sliding-window rate limits |
| Stream | `XADD`, `XREADGROUP`, `XACK`, `XAUTOCLAIM` | Append-only log with consumer groups and acknowledgements |
| Bitmap | `SETBIT`, `BITCOUNT` | Compact per-id flags (daily active by user id) |
| HyperLogLog | `PFADD`, `PFCOUNT` | Approximate distinct counts in at most about 12 KB per key (standard error 0.81 percent) |
| Geospatial | `GEOADD`, `GEOSEARCH` | Nearby lookups |

Operational rules:
- Never run `KEYS *` in production; iterate with `SCAN`.
- Avoid big keys (huge hashes, lists or values) that block the single-threaded command loop on access or deletion; use `UNLINK` for asynchronous deletion of large keys.
- Watch hot keys; replicate reads or split keys when one key dominates traffic.
- In clustered mode keys map to 16384 hash slots; multi-key operations require all keys in one slot, achieved with hash tags such as `cart:{user42}:items` and `cart:{user42}:meta`.

### A2. Expiry and eviction
- TTLs: `SET key value EX seconds` or `EXPIRE key seconds`; expired keys are removed lazily on access and by periodic sampling, so memory is not freed instantly.
- `maxmemory` caps memory; `maxmemory-policy` decides what to evict:

| Policy | Evicts | Use when |
|---|---|---|
| `noeviction` | Nothing; writes fail when full | Store holds data that must not disappear (queues, sessions without other source) |
| `allkeys-lru` | Least recently used, any key | General cache where every key is re-creatable |
| `allkeys-lfu` | Least frequently used, any key | Cache with stable popular items and scans of one-off keys |
| `allkeys-lrm` / `volatile-lrm` | Least recently modified (recent Redis releases only) | Reads should not keep stale, rarely written keys alive |
| `volatile-lru` / `volatile-lfu` | Only keys with TTL; behave like `noeviction` when no key has a TTL | Mixed cache and persistent keys in one instance (better to separate instances) |
| `volatile-ttl` | Keys with the shortest remaining TTL | TTL encodes priority |
| `allkeys-random` / `volatile-random` | Random | Uniform access patterns |

### A3. Persistence options
| Option | Behaviour | Data loss window on crash |
|---|---|---|
| None | Pure cache | Everything |
| RDB snapshots | Periodic point-in-time dumps (fork plus copy-on-write; plan memory headroom) | Since last snapshot |
| AOF `appendfsync everysec` | Append-only log of writes, fsync each second | About one second |
| AOF `appendfsync always` | Fsync every write | Minimal, at significant throughput cost |
| AOF plus RDB | Fast restarts with log durability | As per AOF setting |

Replication to replicas is asynchronous by default; a failover can lose recent writes. Do not use a cache as the system of record unless its durability and failover semantics have been validated for that purpose.

### A4. Caching patterns
| Pattern | Read path | Write path | Trade-offs |
|---|---|---|---|
| Cache-aside (lazy loading) | App reads cache; on miss reads DB and populates | App writes DB, then deletes (not updates) the cache key | Simple and common; stale window possible; first request after miss is slow |
| Read-through | Cache library loads from DB on miss | As cache-aside | Centralises loading logic |
| Write-through | Reads hit warm cache | Write goes to cache and DB synchronously | Fresh cache, higher write latency, caches data nobody reads |
| Write-behind | Reads hit cache | Cache acknowledges, persists asynchronously | Fast writes, risk of loss and ordering issues; rarely appropriate for critical data |
| Write-around | Cache populated on read only | Writes bypass cache | Avoids polluting cache with write-once data |

Invalidation guidance:
- Delete the key after the database transaction commits; deleting before commit lets a concurrent reader repopulate stale data.
- A race remains (reader loads old value, writer commits and deletes, reader sets stale value). Mitigate with short TTLs as a safety net, versioned keys (`product:42:v17`), or a delayed second delete; for strict freshness, do not cache or use change-data-capture-driven invalidation.
- Include every input that affects the value in the key (tenant, locale, permissions) to avoid serving one user's data to another.

### A5. Stampede (thundering herd) protection
When a hot key expires, many requests recompute it simultaneously and overload the database.
- **TTL jitter**: add random spread (for example plus or minus 10 percent) so keys do not expire together.
- **Request coalescing (single-flight)**: within a process, only one in-flight recomputation per key; others wait for its result.
- **Distributed recompute lock**: `SET lock:product:42 <token> NX PX 5000`; the winner recomputes, others serve stale data or wait briefly.
- **Stale-while-revalidate**: store a soft expiry inside the value; after soft expiry serve the stale value and refresh in the background; hard TTL is longer.
- **Probabilistic early refresh**: each reader refreshes early with a probability that rises as expiry approaches, spreading recomputation.

Lock release must only delete the lock if the caller still owns it (compare token and delete atomically with a server-side script). Expiring locks do not guarantee mutual exclusion under process pauses or clock issues; when correctness depends on exclusivity, use fencing tokens checked by the protected resource or a database lock.

### A6. Security and operations
- Never expose the server to untrusted networks; enable authentication and ACLs, TLS, and disable or rename dangerous commands where supported.
- Monitor memory usage versus `maxmemory`, evictions, hit ratio, latency, connected clients, replication offset, and persistence status (last successful save or AOF rewrite).
- Size for fork overhead during snapshots and AOF rewrites.

## Part B. Vector databases and indexes

### B1. Concepts
- **Embedding**: dense vector produced by a model; vectors from different models or versions are not comparable. Store the model id and version with every vector.
- **Distance metrics**: cosine distance, inner (dot) product, Euclidean (L2). Use the metric the embedding model was trained for; with unit-normalised vectors, cosine and dot product give the same ranking.
- **Exact k-NN**: compares the query with every vector; perfect recall, cost linear in collection size. Fine for up to roughly hundreds of thousands of vectors at modest QPS, and always useful as ground truth.
- **Approximate nearest neighbour (ANN)**: trades recall for speed and memory.

### B2. ANN index families
| Index | Idea | Key parameters | Strengths | Weaknesses |
|---|---|---|---|---|
| HNSW | Multi-layer proximity graph searched greedily | `M` (links per node), `ef_construction` (build beam), `ef_search` (query beam) | High recall at low latency; incremental inserts | Memory heavy; slow builds; deletes leave tombstones needing rebuild or cleanup |
| IVF (inverted file) | Cluster vectors (k-means into `nlist` lists); search `nprobe` nearest lists | `nlist`, `nprobe` | Lower memory, faster build | Needs training on representative data; recall drops if data distribution shifts; retrain periodically |
| Product quantization (PQ) and variants | Compress vectors into short codes | Number of sub-vectors, bits per code | Large memory savings | Lower accuracy; usually re-rank with full vectors |
| Disk-based graph indexes | Graph stored on SSD with compressed vectors in memory | Engine-specific | Billions of vectors with modest RAM | Higher latency, engine-specific tuning |

Tuning heuristics (starting points only): HNSW `M` 16 and `ef_construction` 64 to 200, then raise `ef_search` until recall target is met; IVF `nlist` around rows / 1000 up to a million rows and the square root of the row count beyond that, `nprobe` starting near the square root of `nlist`, then raise `nprobe` until recall target is met.

### B3. Measuring recall versus latency
1. Sample a few hundred representative queries (from logs, with personal data removed).
2. Compute ground truth top-k with exact search.
3. For each parameter setting, measure recall@k = |ANN top-k intersect exact top-k| / k averaged over queries, plus p50/p99 latency and memory.
4. Choose the cheapest setting that meets the recall target (for example recall@10 of at least 0.95) and the latency budget at expected concurrency.
5. Re-measure after data growth, distribution change or embedding model change.

Retrieval quality for an application (relevance, not just ANN recall) is evaluated with labelled queries; see `information-retrieval` and `rag-engineering`.

### B4. Filtering and metadata
| Approach | Behaviour | Risk |
|---|---|---|
| Post-filter | ANN returns k candidates, then filter | Selective filters return fewer than k results; fetch more candidates or iterate |
| Pre-filter | Filter first, then search only matching vectors | With graph indexes, restricted traversal can hurt recall; for small filtered sets exact search is better |
| Filter-aware index | Engine integrates filter into traversal or partitions by filter | Engine-specific capability; verify behaviour with tests |
| Partition by tenant or category | Separate index per partition | Many small indexes; strong isolation |

Multi-tenant access control must be enforced as a mandatory filter or physical partition, never left to prompt logic or client-side filtering.

### B5. pgvector example (PostgreSQL extension)
```sql
CREATE EXTENSION IF NOT EXISTS vector;

CREATE TABLE doc_chunks (
  id             bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  tenant_id      bigint NOT NULL,
  embedding_model text  NOT NULL,
  embedding      vector(768) NOT NULL,
  content        text   NOT NULL
);

CREATE INDEX doc_chunks_embedding_hnsw
  ON doc_chunks USING hnsw (embedding vector_cosine_ops)
  WITH (m = 16, ef_construction = 64);

SET hnsw.ef_search = 100;  -- default 40; use SET LOCAL inside a transaction for one query; higher improves recall, costs latency

SELECT id, content, embedding <=> $1 AS cosine_distance
FROM doc_chunks
WHERE tenant_id = $2 AND embedding_model = 'model-a-v2'
ORDER BY embedding <=> $1
LIMIT 10;
```
Operators: `<->` Euclidean distance, `<=>` cosine distance, `<#>` negative inner product. The operator class in the index must match the operator in `ORDER BY`. HNSW defaults are `m = 16` and `ef_construction = 64`. IVFFlat alternative: `USING ivfflat (embedding vector_cosine_ops) WITH (lists = 1000)` built after loading representative data, with `SET ivfflat.probes = 32` (pgvector 1.0 defaults to the square root of `lists`; earlier releases default to 1). Indexable dimensions: `vector` up to 2,000, `halfvec` up to 4,000 (index a `halfvec` expression for larger embeddings), `bit` up to 64,000. Filtered queries: pgvector 1.0 HNSW scans continue until enough rows pass the filter, bounded by `hnsw.max_scan_tuples` (default 20,000); IVFFlat and releases 0.8.x need `SET ivfflat.iterative_scan` or `hnsw.iterative_scan` explicitly; before 0.8 a selective filter can return fewer than `LIMIT` rows. `NULL` vectors (and zero vectors under cosine) are not indexed.

### B6. Operations checklist
- Store model id and version; re-embed and rebuild indexes on model change, using a parallel index or table and switching atomically.
- Plan memory: HNSW indexes for large collections may need tens of GB; check the index size and whether it fits in memory.
- Index builds are CPU and memory intensive; schedule them and set build memory parameters deliberately.
- Back up source text and metadata; embeddings can be regenerated but at cost and only if the model is still available.
- Deletions and updates: confirm how the engine reclaims space and whether recall degrades with many tombstones.
- Treat stored content as sensitive as its source; vectors can leak information about the source text.
