# Chunking and context assembly

## 1. Chunking strategies

| Strategy | Algorithm | Good for | Watch out for |
| --- | --- | --- | --- |
| Fixed-size | Slide a window of N tokens with O tokens overlap | Uniform text without structure (transcripts, OCR) | Splits sentences, tables and steps; overlap duplicates content |
| Recursive | Split on the coarsest separator (section, paragraph, line, sentence, word) and recurse on pieces still above the size cap; merge small neighbours | General prose and wikis | Separator list must suit the format; tables need special handling |
| Structure-aware | Follow document structure (Markdown or HTML headings, PDF outline, slide boundaries, code functions or classes, table rows); cap size inside each unit | Manuals, policies, API docs, code | Requires good parsing; very long sections still need recursive splitting |
| Semantic | Embed sentences; start a new chunk where similarity between adjacent windows drops below a threshold | Long unstructured narrative with topic shifts | Extra embedding cost at ingestion; threshold tuning; gains often small versus structure-aware |
| Parent-child | Index small child chunks; on hit, return the parent section | Precise lookup plus context for reasoning | Parent may exceed budget; dedupe children of the same parent |
| Per-record | One chunk per row, ticket, FAQ entry or product | Naturally atomic records | Very short records benefit from adding title and category text |

### Size and overlap trade-offs
- Smaller chunks: higher retrieval precision, sharper citations, more chunks to rank, higher risk of losing context (pronouns, preconditions).
- Larger chunks: more context per hit, fewer boundary splits, lower embedding specificity, more tokens per answer, more distracting text.
- Overlap of 10 to 20 percent mitigates boundary splits; beyond that, near-duplicate results crowd the top k.
- Embedding models have a maximum input length; text beyond it is truncated at encoding time. Keep chunks under the limit with the prepended title and section path included.
- Measure token sizes with the tokenizer of the embedding model and of the generator separately; they differ.

### Experiment procedure
1. Fix the retriever, reranker and generator.
2. Build indexes for two or three configurations, for example structure-aware 256 tokens with 32 overlap, structure-aware 512 with 64, and parent-child (child 128, parent section).
3. Measure retrieval recall@k of supporting spans (map spans to chunks), faithfulness, correctness, tokens per answer and p95 latency on the evaluation set.
4. Prefer the smallest configuration within tolerance of the best correctness; record the decision and re-run when the corpus or models change.

Recursive splitter sketch (token counting via the target tokenizer):

```python
SEPARATORS = ["\n## ", "\n### ", "\n\n", "\n", ". ", " "]

def split(text, max_tokens, count, seps=SEPARATORS):
    if count(text) <= max_tokens:
        return [text]
    if not seps:
        raise ValueError("cannot split below max_tokens")
    sep, rest = seps[0], seps[1:]
    pieces, current = [], ""
    for part in text.split(sep):
        candidate = part if not current else current + sep + part
        if count(candidate) <= max_tokens:
            current = candidate
        else:
            if current:
                pieces.append(current)
            current = part
    if current:
        pieces.append(current)
    out = []
    for p in pieces:
        out.extend(split(p, max_tokens, count, rest) if count(p) > max_tokens else [p])
    return out
```

Add overlap and title or section prefixes after splitting, then re-check the size cap.

## 2. Metadata to attach to every chunk
- chunk id (stable), parent document id, section path, position
- source URL or path, title, source type, authority level
- version, effective date, ingested at, content hash
- tenant, ACL groups or a reference to the ACL record
- language, product or domain tags used for filtering

## 3. Context assembly

### Budget
Compute in tokens with the generator's tokenizer and chat template, including role markers and special tokens:

```text
available = window - (system + tools + history + question + max_output + margin)
```

If `available` is small, reduce history first (summarise older turns), then reduce the number of chunks, then compress chunks (extract the most relevant sentences), and only then consider a larger-context model.

### Selection and ordering
1. Take reranked candidates in order; drop exact and near duplicates (same parent and high text overlap).
2. Cap chunks per document so one long document cannot crowd out others, unless the question targets a single document.
3. Group selected chunks by document and keep their original order within a document so procedures read correctly.
4. Put the strongest evidence early; models can under-use material buried in the middle of long contexts, so test ordering on your own data rather than assuming.
5. Include date and authority metadata so the model can apply a conflict rule.

### Formatting
- Wrap each chunk in explicit delimiters with an id attribute; escape or neutralise any delimiter strings that appear inside the content itself.
- Keep instructions outside the source blocks, in the system or developer message.
- Keep citation ids short and opaque (S1, S2) and map them back to URLs after generation, so the model cannot invent plausible URLs.

Sketch (chunks already reranked, best first; `count_tokens` uses the generator's tokenizer):

```python
import re

_TAG = re.compile(r"</?\s*source\b", re.IGNORECASE)

def neutralise(s):                                     # stop content from opening or closing a source block
    return _TAG.sub(lambda m: m.group(0).replace("<", "&lt;"), str(s))

def assemble(chunks, budget, count_tokens):
    used, parts, seen = 0, [], set()
    for c in chunks:                                   # already reranked, best first
        if c.text_hash in seen:
            continue
        title = neutralise(c.title).replace('"', "'")
        block = (f'<source id="{c.cite_id}" title="{title}" date="{c.effective_date}">\n'
                 f"{neutralise(c.text)}\n</source>")
        cost = count_tokens(block)
        if used + cost > budget:
            break
        parts.append(block); used += cost; seen.add(c.text_hash)
    return "\n".join(parts)
```

### Conversation follow-ups
- Rewrite the follow-up into a standalone query using recent turns before retrieval, and log both.
- Do not reuse previous retrieved context blindly; re-retrieve for each turn and keep only cited sources from earlier turns if needed.

## 4. Abstention design
- Retrieval gate: if the best reranker score is below a threshold calibrated on unanswerable cases, skip generation and return a no-answer response with suggested next steps.
- Generation gate: the model sets an abstained flag when sources are insufficient.
- Verification gate: if post-checks find unsupported claims, regenerate once with the failure list, else abstain.
- Measure false abstention (answerable but declined) alongside false answers; tune thresholds on a validation split.
