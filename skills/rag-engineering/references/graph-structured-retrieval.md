# Graph-structured retrieval

Load this reference when plain chunk retrieval fails on questions that need relationships across documents (who owns which system, what depends on what) or corpus-wide synthesis ("main themes across all incident reports"), and a graph of entities and relations is being considered. Graph approaches cost more to build and maintain than a vector index; adopt one only when an evaluation shows it beats the plain retrieval baseline on the questions that matter.

## 1. When a graph is worth trying

- Questions need multi-hop joins across documents that rarely co-occur in one chunk.
- Users ask global or summarising questions over a whole corpus, which top-k retrieval answers poorly because no single passage holds the answer. Published GraphRAG work (entity graph plus pre-generated community summaries) targets exactly this query class.
- The domain already has stable identifiers (service ids, product codes, people directories) that make entity resolution reliable.

Do not build a graph for single-fact lookup questions that hybrid retrieval and reranking already answer.

## 2. Extraction with provenance

- **Should:** Store, for every entity and relation, the source document id, version and character span (or chunk id) it was extracted from, plus the extractor model and prompt version. An edge without provenance cannot be cited or audited.
- Extract with a fixed schema of entity types and relation types; reject or queue for review anything outside it instead of letting the extractor invent types.
- Keep extraction confidence and mark relations inferred by the model separately from relations stated in the text.
- Carry access-control metadata from each source span onto the nodes and edges derived from it. A node merged from several sources is visible only to identities allowed to read at least one supporting source, and then only with the attributes, edges and spans that come from sources the caller can read; answers may cite only those spans.

## 3. Deduplication and entity resolution

- Resolve entities in stages: exact match on canonical identifiers, normalised names and aliases, then embedding or fuzzy candidates confirmed by a rule or a reviewer.
- Record every merge with its evidence so it can be undone; a wrong merge silently joins unrelated facts.
- Measure resolution quality on a labelled sample (pairwise precision and recall of merges) before relying on traversal.

## 4. Answering by traversal

1. Link entities in the question to graph nodes; if none link confidently, fall back to plain retrieval.
2. Expand a bounded neighbourhood (fixed hop limit and fan-out cap) filtered by relation types relevant to the question and by the caller's permissions.
3. Pull the source spans behind the traversed nodes and edges into the context, not only the graph triples, so the generator can quote and cite text.
4. For corpus-wide questions, answer from maintained summaries of graph communities or topics, each linked to its supporting spans, and combine partial answers. Use only summaries the caller may read in full: a summary built from several sources is readable only by identities allowed to read every one of them, so build summaries per access partition (tenant, classification or group set) rather than one corpus-wide set. If no permitted summary exists, fall back to traversal or plain retrieval over permitted spans instead of using a broader summary.
5. Apply the same grounding and citation checks as plain RAG ([Grounding and citation checks](grounding-and-citation-checks.md)).

## 5. Maintained synthesised pages

If the system keeps generated summary pages per entity or community, treat them as derived data: record the source versions they were built from, rebuild them when those sources change or are deleted, never let a summary outlive the deletion of its only source, and give each summary the intersection of its sources' access controls, not the union. Summaries must not be cited as primary evidence; cite the underlying spans.

## 6. Evaluation against the baseline

**Should:** Compare the graph pipeline with the best plain retrieval pipeline (hybrid plus reranker) on the same judged question set before adoption, split into single-fact, multi-hop and global slices. Report answer correctness, citation precision, abstention on unanswerable questions, latency, build and refresh cost, and extraction error rates. Adopt only for the slices where the graph wins beyond the agreed tolerance, and route other questions to the baseline.

Also test: a deleted source disappears from nodes, edges and summaries; a restricted span never reaches an unauthorised caller through a merged node or a community summary; and a wrong merge is detected by the labelled resolution sample.

## 7. Limitations

Graph construction quality depends on the extractor and the schema; reported gains from published graph approaches come from specific corpora and question types and may not transfer. Re-measure on your own data.
