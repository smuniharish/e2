# Worked AI solution selection examples

Each example follows the same structure: request, task contract, hard constraints, ladder walk, decision, guardrails and revisit triggers. They are illustrative patterns; real decisions require measurement on a task-specific golden set.

## Example 1: "Use an LLM to calculate shipping charges from the order"

- **Contract**: input order (items, weights, destination postcode, service level); output charge in currency to two decimals; consumer is checkout; wrong output means over- or under-charging customers.
- **Hard constraints**: exact and reproducible; auditable for disputes; p95 < 50 ms.
- **Ladder walk**: the rate card is a table keyed by zone and weight band plus surcharges. A deterministic function with a zone lookup and banded rates covers 100% of golden cases.
- **Decision**: deterministic code plus a versioned rate table. No model.
- **Where AI might still help**: an offline assistant that drafts rate-table updates from carrier PDFs, reviewed by a human and validated by tests before publishing.
- **Revisit**: never for the calculation itself.

## Example 2: Support ticket routing to 12 queues

- **Contract**: input ticket subject, body, product, customer tier; output one of 12 queues or "needs human"; misroutes cost about 20 minutes of agent time; no customer-visible harm.
- **Data**: 180,000 historical tickets with final-queue labels; about 8% were re-routed (label noise).
- **Hard constraints**: p95 < 300 ms; personal data must stay in region.
- **Ladder walk**:
  1. Rules: keyword rules handle password resets and invoice requests (about 35% of volume) with near-perfect precision on the golden set.
  2. Classical ML: TF-IDF plus logistic regression and a gradient-boosting model on metadata reach the target macro-F1 on the remaining tickets, sub-10 ms inference, in-region hosting trivial.
  3. LLM prompt: slightly better on rare queues, but adds latency, a cross-region data flow and recurring token cost.
- **Decision**: rules for the deterministic slice; linear text classifier for the rest; abstain to "needs human" below a calibrated probability threshold. LLM rejected for now on data-residency and cost grounds.
- **Guardrails**: threshold tuned on validation data to cap misroutes; weekly monitoring of queue-level precision from agent re-routes.
- **Revisit**: if new queues appear faster than labels accumulate, or a compliant in-region LLM becomes available and the rare-queue gap matters.

## Example 3: Answering employee questions about HR policy

- **Contract**: input free-text question; output an answer with citations to policy sections, or "I don't know, contact HR"; wrong answers can cause policy breaches.
- **Data**: 400 policy documents, updated monthly; no labelled Q&A.
- **Ladder walk**:
  1. Rules or FAQ lookup: covers top 30 questions; insufficient for the long tail.
  2. Search only: returns relevant sections but users want a direct answer.
  3. LLM prompting alone: answers from parametric memory, not current policy; fails the citation requirement.
  4. RAG: hybrid lexical plus dense retrieval over chunked policies, answer constrained to retrieved passages with citations, abstain when retrieval confidence is low.
  5. Fine-tuning: rejected; facts change monthly, and the problem is knowledge, not behavior.
- **Decision**: RAG, with the FAQ lookup as a fast path.
- **Guardrails**: access control applied at retrieval (employees only see documents they may see); citation-required output schema; groundedness checks in evaluation; high-impact topics (disciplinary, legal) routed to HR.
- **Revisit**: on corpus size growth beyond index capacity, or if evaluation shows retrieval misses dominate errors.

## Example 4: "Build an agent to process invoices"

- **Contract**: input PDF invoice; output structured record (supplier, invoice number, dates, line items, totals, tax) posted to the ERP after three-way match.
- **Ladder walk**:
  1. Template parsers work for the top 20 suppliers (60% of volume) with exact field positions.
  2. For the long tail, a document-understanding model or LLM with schema-constrained output extracts fields.
  3. Validation (sum of lines equals total, tax arithmetic, supplier exists, PO match) is deterministic code.
  4. The process steps are fixed: extract, validate, match, post or escalate. No step requires the model to choose what to do next.
- **Decision**: workflow, not an agent. Models are used only for extraction of non-templated invoices. Posting to the ERP happens only after deterministic validation; mismatches go to a human queue.
- **Why not an agent**: fixed sequence, financial side effects, need for audit trail; an agent adds cost and unpredictability without benefit.

## Example 5: Demand forecasting for 2,000 SKUs

- **Contract**: weekly forecast per SKU and store for 8 weeks; consumed by replenishment; under-forecast causes stockouts, over-forecast causes waste.
- **Ladder walk**:
  1. Seasonal naive forecast (same week last year, scaled) as the baseline.
  2. Statistical models per series (exponential smoothing) beat naive on stable SKUs.
  3. Global gradient-boosting model with lag, calendar, price and promotion features beats per-series models on promoted and intermittent SKUs, evaluated with rolling-origin backtests.
  4. Deep sequence models: not justified at this scale without evidence of further gains.
  5. LLM: not appropriate for numeric forecasting.
- **Decision**: global gradient boosting with quantile outputs; seasonal naive retained as fallback and as monitoring benchmark.
- **Metric**: weighted error tied to stockout and waste costs, evaluated per segment, plus quantile coverage.

## Example 6: Coding assistant that fixes failing tests in a repository

- **Contract**: input repository and failing test; output a patch that makes tests pass without breaking others; reviewed by a human before merge.
- **Ladder walk**: the steps are not known in advance (which files to read, what to try, how many iterations); feedback from running tests is essential; the side effect (a proposed patch) is reversible and reviewed.
- **Decision**: agentic workflow is justified. Constrain it: sandboxed execution, read/write only within the repository, no network or secrets, iteration and token caps, mandatory human review before merge.
- **Evaluation**: task success rate on a held-out set of real historical failures, regression rate, cost and wall time per task.

## Pattern summary

| Signal in the request | Usual answer |
| --- | --- |
| Exact calculation, lookup, format validation | Code |
| Explicit objective with constraints | Algorithm or solver |
| Tabular history with labelled outcomes | Classical ML with a simple baseline |
| Images, audio or large labelled text corpora | Pretrained deep model, fine-tuned if needed |
| Find relevant existing items | Retrieval and ranking |
| Language task with few labels | LLM prompting with validation |
| Answers must cite changing private knowledge | RAG |
| Stable narrow task, high volume, many examples | Fine-tune or distil |
| Open-ended multi-step task with feedback and reversible actions | Bounded agent |
