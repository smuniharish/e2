# Embeddings and reranking for RAG

Contents: selection decisions; embedding model selection procedure; query and document encoding; dimension and quantisation trade-offs; hybrid retrieval and reranker choice; drift and re-embedding migration; failure modes and recovery; verification; version notes; limitations.

Load this reference when choosing, compressing or replacing the embedding model or reranker behind a RAG system. Retrieval fundamentals (BM25, ANN index parameters, fusion, metric formulas) live in `information-retrieval`: see its [ANN and hybrid tuning](../../information-retrieval/references/ann-and-hybrid-tuning.md) and [Retrieval evaluation](../../information-retrieval/references/retrieval-evaluation.md) references. This file covers the decisions specific to the embedding and reranking stages and their lifecycle.

## 1. Decision guidance

| Question | Default | Change it when |
| --- | --- | --- |
| Which embedding model? | Two or three candidates shortlisted from a public benchmark, chosen on your own judged queries | Domain vocabulary, language mix or licence rules out the shortlist |
| How many dimensions? | The model's native size | Index memory or latency is the binding constraint and a truncated size keeps recall within tolerance |
| Store float32? | Yes for small corpora | Memory or cost dominates; try int8 first, binary with rescoring for very large corpora |
| Dense only? | No; hybrid with BM25 | Queries are purely paraphrastic and the judged set shows no lexical gain |
| Reranker? | Cross-encoder over a fused shortlist when top-k precision drives answer quality | Latency budget cannot absorb it, or measured gain is within noise |
| LLM as reranker? | Only when cross-encoder gain plateaus and cost per query is acceptable | Never as the sole relevance gate without calibration against judged labels |

## 2. Embedding model selection procedure

1. Build or reuse a judged set: real queries, graded relevance labels, including identifier-heavy, multilingual and no-answer queries (`information-retrieval` evaluation reference covers pooling and judging).
2. Shortlist from a public benchmark such as MTEB, filtering by task type (retrieval), language, maximum input length, licence and hosting constraints. Leaderboard rank is a shortlist signal only; benchmark data may overlap with model training data and rarely matches your domain.
3. Encode the corpus with each candidate using the model's documented query and document prompts or prefixes. Many retrieval models are asymmetric; omitting the query instruction is a common silent loss.
4. Measure recall@k at the shortlist depth the reranker or context window consumes, and nDCG@10 for ranking quality, per query slice. Report confidence intervals or paired comparisons (`llm-evaluation` statistics).
5. Record latency per batch, index memory, encoding cost for the full corpus and per update, and maximum sequence length (text beyond it is truncated, which interacts with chunk size).
6. Choose the cheapest candidate within tolerance of the best on the slices that matter, then pin the exact model revision.

## 3. Dimension and quantisation trade-offs

- Memory per vector is dimensions times bytes per value; float32 uses 4 bytes, int8 1 byte, binary 1 bit.
- **Matryoshka truncation**: models trained with a Matryoshka objective keep most quality when you keep only the leading dimensions. Truncate only models documented as Matryoshka-trained, and re-normalise after truncation if you use cosine or dot product.
- **int8 scalar quantisation**: needs calibration embeddings to set per-dimension ranges; calibrate on a sample representative of the corpus, not on queries alone.
- **Binary quantisation**: 32x smaller than float32 and compared with Hamming distance. Retrieve a larger candidate set with binary vectors, then rescore with float query embeddings against int8 or float document embeddings to recover most of the loss.
- Combine truncation and quantisation only after measuring each separately; losses can compound on specialised slices even when the aggregate looks fine.
- Vector engines implement their own quantisation (product, scalar, binary); measure the engine's mode, not just the library-side result.

## 4. Hybrid retrieval and reranking patterns

- **Hybrid first stage**: run BM25 and dense retrieval and fuse (reciprocal rank fusion needs no score calibration). Keep lexical retrieval for codes, names and error strings, which embeddings blur.
- **Cross-encoder reranking**: score query and passage jointly over the fused shortlist. Size the shortlist from the latency budget: reranker cost grows with candidates times input length, so measure p95 at the chosen depth on production hardware.
- **Input shaping**: rerank on title plus the best passage, truncated deliberately to the reranker's maximum sequence length; record the truncation length with the model version.
- **Thresholds**: raw reranker scores are not probabilities and shift between models. If you drop candidates below a score, set the threshold on judged data and re-derive it whenever the reranker changes.
- **Permission filtering** happens before reranking and context assembly; a reranker must never see documents the user cannot read.

## 5. Drift and re-embedding migration

Embeddings from different models, or different revisions of one model, are not comparable; mixing them in one index silently corrupts similarity. Treat a model change as a data migration.

1. **Plan**: estimate tokens to re-encode, throughput, cost and wall-clock time; confirm storage for two indexes.
2. **Build in parallel**: write a new index (blue/green) keyed by model id and revision; dual-write new and updated documents to both indexes until cutover.
3. **Shadow evaluation**: run the judged set and a sample of live queries against both; compare recall@k, nDCG and end-to-end RAG answer quality, per slice.
4. **Cutover**: switch an alias or routing flag, not application code, and keep query encoding and index model in lockstep (a query embedded with the new model must hit the new index).
5. **Rollback**: keep the old index and dual-write until the new one has served a full traffic cycle without regression.
6. **Retire**: delete the old index and record the migration in the model registry (`mlops`).

Also monitor for drift without a model change: new document types, new languages or a shift in query mix lower recall even when the model is fixed. Track zero-result rate, the similarity distribution of top hits and periodic judged-set scores.

## 6. Failure modes and recovery

| Failure | Symptom | Recovery |
| --- | --- | --- |
| Missing query instruction or prefix | Recall well below the model's published behaviour | Apply the documented prompts to queries and documents; re-encode documents if their prefix was wrong |
| Mixed model versions in one index | Erratic results after partial re-indexing | Rebuild into a fresh index; enforce model id on every write |
| Truncated inputs | Long chunks rank poorly on content past the limit | Align chunk size with the model's maximum sequence length |
| Over-quantised index | Good aggregate, poor jargon or multilingual slices | Rescore with higher precision, widen candidates or step back to int8 |
| Reranker threshold copied across models | Sudden drop in answered queries | Recalibrate thresholds on judged data per model |
| Reranker latency spike | p95 exceeds budget under load | Reduce shortlist depth or input length, batch requests, or use a smaller reranker |

## 7. Verification

- Paired comparison of old and new configurations on the same judged queries, with slice-level recall@k and nDCG@10.
- Index memory and p50/p95 latency measured at production corpus size and concurrency.
- End-to-end RAG check after any retrieval change: grounding and citation checks ([Grounding and citation checks](grounding-and-citation-checks.md)) because better recall can still change answer behaviour.
- A model-id assertion test: query encoder and index metadata must match.
- Permission test: a restricted document never reaches the reranker or context for an unauthorised user.

## 8. Version notes

Verified 2026-12-27:

- Sentence Transformers latest release v6.3.0 (2026-11-11), https://github.com/UKPLab/sentence-transformers/releases. Embedding quantisation (binary, ubinary, int8 with calibration embeddings, and float rescoring) is documented at https://sbert.net/examples/sentence_transformer/applications/embedding-quantization/README.html; the documentation reports rescoring retaining up to about 96% of retrieval performance for binary vectors in its experiments.
- Matryoshka training and `truncate_dim`: https://sbert.net/examples/sentence_transformer/training/matryoshka/README.html. Its reported retention figures come from specific experiments; re-measure on your data.
- The Sentence Transformers "Migrating from v5.x to v5.4+" notes rename the CrossEncoder `max_length` property to `max_seq_length`; the old name still works with a deprecation warning. Check the API of the installed version before copying older snippets.
- MTEB benchmark and leaderboard: https://github.com/embeddings-benchmark/mteb and https://huggingface.co/spaces/mteb/leaderboard.

## 9. Limitations

- Benchmark and library figures are indicative; only your judged set decides.
- This reference does not cover training or fine-tuning embedding models (`natural-language-processing`) or engine-specific index tuning (`information-retrieval`).
- Multimodal and late-interaction (multi-vector) retrieval have different storage and scoring costs and need their own evaluation.
