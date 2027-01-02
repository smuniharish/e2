# RAG design decisions

Trade-off tables for the main design choices in a retrieval-augmented generation pipeline. Each row names the options and the evidence that should decide between them; measure on your own evaluation set rather than adopting the example ranges as defaults.

## Decision table

| Decision | Option A | Option B | Choose by |
| --- | --- | --- | --- |
| Chunking | Fixed-size with overlap | Structure-aware recursive | Structured docs (manuals, policies, wikis): structure-aware. Unstructured transcripts or OCR text: fixed or sentence-based. Semantic splitting only if evaluation shows a gain worth the extra ingestion cost |
| Chunk size | Small (100-250 tokens) | Large (500-1,000 tokens) | Small favours precise factual lookup and citation; large favours reasoning over procedures. Use small-to-big when both matter |
| Context amount | Few top chunks (3-5) | Many chunks (20+) | More context raises recall but adds cost, latency and distraction; measure faithfulness and correctness as k grows and stop at the plateau |
| Long-context model vs retrieval | Whole documents in context | Retrieve passages | Whole documents only for a small per-question corpus at acceptable cost; retrieval still handles permissions, freshness and scale |
| Grounding check | NLI model per claim | Model-graded faithfulness with rubric | NLI is cheap and deterministic but weak on multi-sentence reasoning and numbers; model graders handle nuance but need calibration against human labels |
| Unanswerable handling | Retrieval score threshold | Model abstention instruction plus verification | Use both: a low-evidence threshold to skip generation, and model abstention for cases where retrieved text is related but insufficient |
| Permissions | Per-tenant index | Shared index with ACL filters | Few large tenants or strict isolation needs: separate indexes. Many tenants or document-level sharing: filters from the authoritative ACL service |

## How to use the table

- Decide in pipeline order: chunking and chunk size first (they change what can be retrieved), then context amount, then grounding checks and abstention, with permissions fixed by the access model rather than by quality trade-offs.
- Record each choice with the evaluation result that justified it, so a later model, embedding or corpus change can re-run the comparison.
- Revisit a decision when the corpus shape changes (new formats, much larger documents, new tenants) or when stage-level metrics in [Component checklist and failure triage](component-checklist-and-triage.md) point at that stage.
