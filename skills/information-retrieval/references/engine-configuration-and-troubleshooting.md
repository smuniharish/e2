# Engine configuration and troubleshooting

Use this reference when configuring BM25 and analyzers in a search engine, adding vector search to PostgreSQL with pgvector, or diagnosing why a query misses a known-relevant document. Defaults and option names change between releases: confirm them against the documentation of the exact engine version you run.

## 1. BM25 parameters and analyzers (Elasticsearch or OpenSearch)

Lucene-based engines use BM25 as the default similarity with `k1 = 1.2` and `b = 0.75`. Lucene's IDF is `log(1 + (N - n(t) + 0.5) / (n(t) + 0.5))`, which is never negative. Recent Lucene versions drop the constant `(k1 + 1)` factor from the numerator; this rescales every score equally and does not change ranking, but it means absolute scores differ from textbook BM25.

Per-field similarity and a custom stemming analyzer (index settings are fixed at creation for similarity; changing them needs a re-index):

```json
{
  "settings": {
    "index": { "similarity": { "tuned_bm25": { "type": "BM25", "k1": 1.2, "b": 0.75 } } },
    "analysis": {
      "analyzer": {
        "english_text": { "type": "custom", "tokenizer": "standard",
                          "filter": ["lowercase", "english_stemmer"] }
      },
      "filter": { "english_stemmer": { "type": "stemmer", "language": "english" } }
    }
  },
  "mappings": {
    "properties": {
      "title":   { "type": "text", "analyzer": "english_text", "similarity": "tuned_bm25" },
      "body":    { "type": "text", "analyzer": "english_text", "similarity": "tuned_bm25" },
      "error_code": { "type": "keyword" },
      "tenant_id":  { "type": "keyword" }
    }
  }
}
```

Tuning guidance:

- Keep defaults until a judged query set shows a problem. Sweep `k1` over roughly 0.6 to 2.0 and `b` over 0.3 to 0.9 on the tuning split only, and confirm on the held-out split.
- Lower `b` when long documents are genuinely more informative (manuals, specifications); raise it when long documents are mostly boilerplate.
- Lower `k1` when repeated terms add little (short titles, tags); higher `k1` lets term repetition keep adding score for longer.
- Store identifiers (error codes, SKUs, ticket ids) in `keyword` fields or with an analyzer that does not split or stem them, and query them alongside the text fields.
- Engine-native reciprocal rank fusion uses a `rank_constant` (default 60 in Elasticsearch) with ranks starting at 1, matching the formula in the skill; check whether your engine version and licence include it before building fusion in application code.

## 2. PostgreSQL with pgvector

HNSW index with an in-query tenant filter:

```sql
CREATE INDEX ON passages USING hnsw (embedding vector_cosine_ops) WITH (m = 16, ef_construction = 64);
SET hnsw.ef_search = 100;
SELECT id FROM passages
WHERE tenant_id = $1
ORDER BY embedding <=> $2
LIMIT 50;
```

Facts to check against the installed pgvector version:

- `<=>` is cosine distance (`<->` L2, `<#>` negative inner product); the operator class in the index (`vector_cosine_ops`) must match the operator in `ORDER BY` or the index is not used.
- HNSW defaults are `m = 16`, `ef_construction = 64` and `hnsw.ef_search = 40`. `ef_search` is the size of the candidate list; set it at least as high as `LIMIT`.
- Filtering is applied after the index scan. Without iterative scans, a condition matching 10 percent of rows with `ef_search = 40` yields only about 4 rows, fewer than `LIMIT`. Iterative index scans (added in 0.8.0 as opt-in `hnsw.iterative_scan` / `ivfflat.iterative_scan`) keep scanning until enough rows pass the filter; newer releases enable them by default for HNSW. Bound the extra work with `hnsw.max_scan_tuples` (default 20000).
- Other filtering options: a B-tree index on the filter column when few rows match (exact scan of the subset), a partial HNSW index per frequent filter value, or LIST partitioning by tenant for isolation.
- IVFFlat: create the index after loading data; start with `lists = rows / 1000` up to 1M rows and `sqrt(rows)` above that, and tune `ivfflat.probes` for recall.
- The `vector` type indexes up to 2,000 dimensions; `halfvec` (half precision) indexes up to 4,000 and halves memory.
- Build time: raise `maintenance_work_mem` so the HNSW graph fits in memory during build, and use parallel workers where available.

## 3. Troubleshooting a miss

| Symptom | Check | Likely fix |
| --- | --- | --- |
| Lexical score looks wrong | Run the engine's explain API on the query and document: per-term TF, IDF and length-normalisation contributions | Adjust analyzer, field boosts or `b` |
| Term should match but does not | Run the analyzer on both query and document text and compare emitted tokens | Fix stemming, tokenisation of codes, synonyms |
| Dense miss on a known-relevant passage | Compute exact similarity between query and passage embeddings | Low similarity: model or chunk boundaries are wrong. High similarity but not retrieved: ANN parameters or filters |
| Filtered query returns too few rows | Count matching rows; check iterative scan settings and `ef_search` | Iterative scans, partial index, partitioning, higher candidate depth |
| Recall drops after re-index | Compare document counts, analyzer versions and embedding model ids between old and new indexes | Rebuild with matching versions; block alias swap until metrics pass |
| Scores shift after engine upgrade | Compare explain output before and after | Re-baseline metrics; absolute scores are not stable across versions |

Further index tuning (HNSW and IVF parameters, recall-latency sweeps, hybrid fusion weights) is in [ANN and hybrid tuning](ann-and-hybrid-tuning.md).
