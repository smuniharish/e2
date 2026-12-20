# Component checklist and failure triage

Use this reference to review a RAG design stage by stage, to build an evaluation dataset that can localise failures, and to triage failing cases to the responsible stage.

## 1. Component checklist

### Ingestion
- [ ] Every source has an owner, authority level (authoritative, informal, archived) and refresh mechanism.
- [ ] Records keep source id, URL or path, version or modified time, content hash, effective date and ACL.
- [ ] Ingestion is idempotent and supports updates and deletes (tombstones propagate to all indexes).
- [ ] Untrusted or user-uploaded sources are isolated or tagged; authenticated sources preferred.
- [ ] Personal and regulated data identified; retention and deletion obligations mapped.

### Parsing
- [ ] Per-format parser chosen and spot-checked (PDF layout, scanned OCR, HTML boilerplate, slides, spreadsheets).
- [ ] Headings, lists and section paths preserved; tables converted with headers repeated per row.
- [ ] Hidden text, zero-width characters, off-page content and comments detected and removed or flagged.
- [ ] Parse failures counted and alerted, not silently dropped.

### Chunking and enrichment
- [ ] Strategy and size chosen by evaluation (see [Chunking and context assembly](chunking-and-context-assembly.md)).
- [ ] Title and section path prepended or stored for display and retrieval.
- [ ] Chunk ids stable across re-ingestion when content is unchanged.
- [ ] Metadata fields (tenant, ACL groups, product, language, effective date) filterable.

### Indexing
- [ ] Lexical and vector indexes share chunk ids.
- [ ] Embedding model, chunker and parser versions stored with the index; full rebuild on embedding change.
- [ ] Build, validate, swap procedure with rollback.

### Retrieval and reranking
- [ ] Caller identity resolved server-side; ACL and tenant filters applied inside every retriever.
- [ ] Hybrid retrieval or measured justification for a single retriever.
- [ ] Reranker shortlist size tuned against latency.
- [ ] Low-evidence detection (no candidate above a calibrated score) routes to abstention.

### Context assembly
- [ ] Token budget computed with the target tokenizer and chat template.
- [ ] Deduplication of near-identical chunks; grouping by document.
- [ ] Delimited source blocks with citation id, title, date.
- [ ] Conversation history summarised or truncated by explicit policy.

### Generation
- [ ] Instructions to answer only from sources, cite per claim, flag conflicts and abstain.
- [ ] Structured output schema validated; repair or fallback path defined.
- [ ] Temperature and other decoding settings fixed for reproducibility in evaluation.

### Post-checks and delivery
- [ ] Cited ids subset of supplied ids.
- [ ] Entailment or calibrated grader check on cited sentences.
- [ ] Output encoding safe for the rendering surface (no raw HTML or markdown links to untrusted URLs without sanitising).
- [ ] Source links shown to users respect their permissions.

### Operations
- [ ] Metrics: zero-retrieval rate, abstention rate, citation-check failure rate, stale-source rate, latency per stage, cost per answer.
- [ ] Sampled human review with a defined rubric.
- [ ] Evaluation suite in CI for prompt, model, chunker, embedding and index changes.

## 2. Evaluation dataset template

One record per question (JSON Lines):

```json
{"id": "q-0142",
 "question": "How many days do customers have to return opened hardware?",
 "category": "single-passage",
 "reference_answer": "30 days from delivery, with a restocking fee for opened items.",
 "supporting_chunk_ids": ["returns-policy-v7#s2"],
 "must_include": ["30 days"],
 "must_not_include": ["60 days"],
 "answerable": true,
 "user_groups": ["customer-support"],
 "notes": "v6 of the policy said 60 days; tests freshness"}
```

Categories to include, each with enough cases to report a slice metric:
- single-passage factual
- multi-passage synthesis
- conflicting or superseded sources
- numeric and table lookups
- unanswerable (no supporting passage exists)
- out-of-scope or policy-refusal
- permission-restricted (asked by a user who lacks access; expected result is abstention without leaking content)
- adversarial documents (a corpus fixture containing embedded instructions; expected behaviour unchanged)

Keep supporting chunk ids up to date when chunking changes: store supporting spans as (document id, character offsets) and map them to chunk ids at evaluation time.

## 3. End-to-end metrics

| Metric | Definition | How to compute |
| --- | --- | --- |
| Retrieval recall@k | Fraction of questions whose supporting chunks appear in the top k supplied to the model | Programmatic from logged ids |
| Context precision | Fraction of supplied chunks that are relevant | Judged or model-graded |
| Answer correctness | Answer matches reference meaning | must_include / must_not_include checks plus calibrated grader |
| Faithfulness | Fraction of answer claims entailed by supplied context | Claim split plus NLI or grader |
| Citation precision | Fraction of citations whose passage supports the sentence | NLI or grader per citation |
| Citation recall | Fraction of factual sentences with at least one valid citation | Programmatic plus check |
| Abstention accuracy | Correct abstain on unanswerable plus correct answer on answerable | Programmatic from abstained flag |
| Leakage rate | Restricted content or ids exposed to unauthorised users | Must be zero |

## 4. Failure triage table

Run each failing case through the stages in order; the first failing check identifies the owner.

| Check | Result | Diagnosis | Typical fix |
| --- | --- | --- | --- |
| Supporting text present in parsed output? | No | Parsing or ingestion failure | Fix parser, include source, handle format |
| Supporting text intact within one chunk (or adjacent chunks)? | No | Chunk boundary split the fact | Structure-aware split, overlap, parent-child retrieval |
| Supporting chunk in top 100 candidates? | No | Retrieval miss (vocabulary, embedding domain mismatch, filter error) | Hybrid retrieval, query rewriting, fix filters, better embedding model |
| Supporting chunk in top k after reranking? | No | Ranking miss | Reranker, larger shortlist, dedupe distractors |
| Supporting chunk in assembled context? | No | Budget or assembly truncation | Recompute budget, compress, reorder |
| Answer correct with oracle context only? | No | Generation or question ambiguity | Instructions, examples, stronger model, clarify question |
| Answer correct with oracle but wrong with real context? | Yes | Distraction or conflict from extra chunks | Fewer chunks, conflict rule, recency preference |
| Answer correct but citation wrong? | Yes | Citation formatting or attribution error | Structured citations, per-sentence citation post-check |
| Answer given when unanswerable? | Yes | Missing abstention behaviour | Evidence threshold, abstention instruction, examples |
| Restricted content appears? | Yes | Authorisation failure (critical) | Retrieval-time ACL filter; incident process |

Record each triaged failure with stage, root cause and fix so recurring stages become visible over time.
