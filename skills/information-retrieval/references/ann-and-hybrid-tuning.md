# ANN and hybrid tuning

Freshness: verify parameter names and defaults against current FAISS, pgvector, Elasticsearch/OpenSearch or vector database documentation; last reviewed 2026-12.

Approximate nearest neighbour (ANN) indexes trade recall for latency and memory. Tune them separately from relevance: first make ANN results close to exact search, then evaluate relevance with the judged query set from [Retrieval evaluation](retrieval-evaluation.md).

## 1. Index families

| Index | How it works | Strengths | Weaknesses | Typical use |
| --- | --- | --- | --- | --- |
| Flat (exact) | Compares the query with every vector | Perfect recall, no build, trivial updates | Linear cost per query | Under roughly 100k vectors, or as ground truth |
| HNSW | Multi-layer proximity graph; greedy search from a top-layer entry point | High recall at low latency; query-time knob | Memory-heavy (vectors plus links); slow builds; removal unsupported (FAISS) or soft-deleted (many databases) | 100k to tens of millions in RAM |
| IVF (flat lists) | k-means into nlist cells; search the nprobe nearest cells | Smaller and faster to build than HNSW | Recall drops when relevant vectors fall in unprobed cells; needs training | Large corpora with moderate recall needs |
| PQ / IVF-PQ | Splits each vector into m sub-vectors and stores a code per sub-vector | Order-of-magnitude memory reduction | Lossy distances; needs reranking with full vectors for high precision | Hundreds of millions of vectors, memory-bound |
| Scalar quantisation (int8 or similar) | Quantises each dimension | About 4x memory reduction vs float32 with small loss | Less compression than PQ | Middle ground; often combined with HNSW |

## 2. HNSW parameters

| Parameter | Meaning | Effect of increasing | Starting range |
| --- | --- | --- | --- |
| M | Maximum neighbours per node per layer (layer 0 usually allows 2M) | Higher recall, more memory, slower build | 16 to 48 (useful range about 4 to 64) |
| efConstruction | Candidate list size while inserting | Better graph quality and recall, slower build; no query cost | 100 to 400 (FAISS default 40, pgvector default 64) |
| efSearch | Candidate list size at query time | Higher recall, higher latency; tunable per query | At least k; sweep 32 to 512 (FAISS default 16, pgvector default 40) |

Memory is roughly the raw vectors (4 x d bytes each for float32) plus link storage proportional to M per vector; for FAISS `IndexHNSWFlat` estimate (4 x d + 8 x M) bytes per vector. Example: 5M vectors at d = 768 in float32 is about 15.4 GB for vectors alone, before graph links and engine overhead. Quantise or reduce dimensionality before adding hardware, but only after checking relevance impact.

FAISS example with inner product on normalised vectors:

```python
import faiss
import numpy as np

xb = np.asarray(doc_vectors, dtype="float32")
faiss.normalize_L2(xb)                       # cosine via inner product
index = faiss.IndexHNSWFlat(xb.shape[1], 32, faiss.METRIC_INNER_PRODUCT)
index.hnsw.efConstruction = 200
index.add(xb)
index.hnsw.efSearch = 128                    # query-time knob
scores, ids = index.search(query_vectors, 50)
```

## 3. IVF and PQ parameters

| Parameter | Meaning | Guidance |
| --- | --- | --- |
| nlist | Number of k-means cells | For N up to about 1M, 4 x sqrt(N) to 16 x sqrt(N); train k-means on 30 x nlist to 256 x nlist representative vectors (FAISS warns below about 39 per cell). pgvector IVFFlat suggests lists = rows / 1000 up to 1M rows and sqrt(rows) above |
| nprobe | Cells searched per query | Main recall-latency knob; sweep 1 to 128 |
| m (PQ) | Number of sub-vectors; with 8-bit codes each vector costs m bytes | d must be divisible by m; larger m keeps more accuracy |
| nbits | Bits per sub-vector code | 8 is standard |

```python
index = faiss.index_factory(d, "IVF4096,PQ64", faiss.METRIC_INNER_PRODUCT)
index.train(training_sample)                 # representative sample, normalised the same way
index.add(xb)
index.nprobe = 32
```

For high precision with PQ, retrieve a larger candidate set (for example 200) with compressed distances, then re-score those candidates with full-precision vectors before returning the top k.

## 4. Recall-latency sweep procedure

1. Sample 1,000 to 10,000 real or held-out queries.
2. Compute exact top k with a flat index: this is ANN ground truth (not relevance ground truth).
3. For each parameter setting, record ANN recall@k = abs(ANN top k intersect exact top k) / k, plus p50 and p95 latency at production concurrency and memory footprint.
4. Plot recall against p95 latency; pick the cheapest setting that meets the recall target (for example 0.95 to 0.99).
5. Re-run relevance metrics on the judged set at the chosen setting to confirm no relevance loss beyond tolerance.
6. Repeat after major corpus growth, embedding model change or engine upgrade.

```python
def ann_recall(ann_ids, exact_ids, k):
    total = 0.0
    for a, e in zip(ann_ids, exact_ids):
        total += len(set(a[:k]) & set(e[:k])) / k
    return total / len(ann_ids)

for ef in (32, 64, 128, 256):
    index.hnsw.efSearch = ef
    _, ids = index.search(queries, 10)
    print(ef, ann_recall(ids, exact_ids, 10))
```

## 5. Filtered vector search

| Strategy | Behaviour | When it works | Risk |
| --- | --- | --- | --- |
| Post-filter | ANN top N, then drop disallowed | Filters keep most documents | Returns fewer than k, or zero, for selective filters |
| Pre-filter with exact search | Filter by metadata, exact scan of the remainder | Filter leaves a small set (thousands) | Slow if filter is broad |
| Filtered ANN (engine-native) | Graph or list traversal skips disallowed nodes | Moderate selectivity | Recall can collapse at very high selectivity; verify per engine |
| Partitioned indexes | One index or partition per tenant or permission group | Few, large tenants; strict isolation | Operational overhead for many small tenants |

Test filtered recall separately at low, medium and high selectivity. Permission filters must come from the authoritative access-control source at query time; cached ACLs need a defined maximum staleness.

## 6. Hybrid fusion details

- **RRF**: fused(d) = sum over retrievers of 1 / (k + rank). k = 60 is a robust default; smaller k emphasises top ranks more. Documents absent from a list contribute nothing from that list. Fuse the top 100 to 200 of each list; fusing only the top 10 discards complementary recall.
- **Weighted score fusion**: normalise each retriever's scores per query (min-max over its candidate list, or z-score), then combine as w * lexical + (1 - w) * dense. Tune w on the tuning split only; report sensitivity to w.
- **Cascade**: lexical and dense candidates, then cross-encoder rerank of the union. The reranker makes fusion choice less critical; measure whether fusion still adds value once reranking exists.
- **Deduplication**: collapse near-duplicate passages from the same parent document before reranking so the final list is not filled with variants of one page.

## 7. Index operations
- Build a new index under a versioned name, validate document count, ANN recall and relevance metrics, then switch an alias atomically; keep the previous index for rollback.
- Store embedding model id, preprocessing version and index parameters as index metadata.
- Deletes in graph indexes are often soft; schedule rebuilds or compaction when the deleted fraction grows.
- Incremental adds to IVF use the original centroids; retrain when the data distribution shifts materially.
