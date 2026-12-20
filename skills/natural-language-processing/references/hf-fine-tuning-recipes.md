# Hugging Face fine-tuning recipes

Implementation details for text fine-tuning that are easy to get subtly wrong. Code targets the Transformers, tokenizers and datasets libraries with fast (Rust-backed) tokenizers.

Freshness: verify against current Hugging Face Transformers documentation for the installed version; last reviewed 2026-12. Recent major versions renamed some arguments (for example `processing_class` replacing `tokenizer` in `Trainer`, `eval_strategy` replacing `evaluation_strategy`, `dtype` replacing `torch_dtype` when loading); check the installed version's signatures.

## Tokenizer call options
| Option | Effect | Guidance |
|---|---|---|
| `truncation=True` with `max_length=N` | Cuts sequences beyond N tokens (including special tokens) | Always set explicitly; measure lengths first |
| `padding=False` in `map`, collator pads | Dynamic padding per batch | Default choice for training |
| `padding="max_length"` | Pads to N for every example | Only for static-shape compilation or accelerators that need fixed shapes |
| `return_overflowing_tokens=True`, `stride=S` | Produces several windows per long input with S tokens of overlap | Long documents; map windows back with `overflow_to_sample_mapping` |
| `is_split_into_words=True` | Input is a list of pre-split words | Token classification; byte-level BPE tokenizers need `add_prefix_space=True` at load time |
| text pair `tokenizer(a, b)` | Adds separator and segment ids as the model expects | NLI, QA, sentence-pair tasks |
| `truncation="only_second"` | Truncates only the second sequence of a pair | QA where the question must stay intact |

Measuring token lengths before choosing `max_length`:
```python
import numpy as np
lengths = [len(ids) for ids in tokenizer(train_texts, truncation=False)["input_ids"]]
print({q: int(np.percentile(lengths, q)) for q in (50, 90, 95, 99)}, max(lengths))
```

Token fertility per language (tokens per whitespace word) reveals under-served languages:
```python
def fertility(texts):
    toks = sum(len(tokenizer.tokenize(t)) for t in texts)
    words = sum(len(t.split()) for t in texts)
    return toks / max(1, words)
```
Fertility is not meaningful for scripts without whitespace; use tokens per character there.

## Token classification (NER) alignment
```python
from transformers import AutoTokenizer, AutoModelForTokenClassification, DataCollatorForTokenClassification

tokenizer = AutoTokenizer.from_pretrained(ckpt)  # add add_prefix_space=True for byte-level BPE models
model = AutoModelForTokenClassification.from_pretrained(
    ckpt, num_labels=len(tag_names),
    id2label=dict(enumerate(tag_names)), label2id={t: i for i, t in enumerate(tag_names)})

def tokenize_and_align(batch):
    enc = tokenizer(batch["tokens"], is_split_into_words=True, truncation=True, max_length=256)
    aligned = []
    for i, word_labels in enumerate(batch["ner_tags"]):
        previous, labels = None, []
        for word_id in enc.word_ids(batch_index=i):
            if word_id is None:
                labels.append(-100)              # special tokens ignored by the loss
            elif word_id != previous:
                labels.append(word_labels[word_id])
            else:
                labels.append(-100)              # only the first subword carries the label
            previous = word_id
        aligned.append(labels)
    enc["labels"] = aligned
    return enc

tokenized = dataset.map(tokenize_and_align, batched=True, remove_columns=dataset["train"].column_names)
collator = DataCollatorForTokenClassification(tokenizer)   # pads labels with -100
```
Evaluate at entity level by converting predictions back to word-level tag sequences (drop positions labelled -100), then compute span F1 (for example with the seqeval package, which consumes lists of BIO tag strings).

Pitfalls:
- `word_ids()` requires a fast tokenizer.
- Words truncated away lose their labels; check how many entities fall beyond `max_length`.
- Mixed tagging schemes (BIO versus BIOES) across sources corrupt spans; normalise first.

## Long documents
Options, in order of simplicity:
1. Head-only truncation when the decisive content is early (titles, subject lines).
2. Head plus tail: keep the first K and last M tokens.
3. Sliding windows with overlap, score each window, aggregate (max for "any mention" labels, mean or attention pooling for overall sentiment).
4. A long-context model, after checking memory and latency.

```python
enc = tokenizer(long_texts, truncation=True, max_length=512, stride=128,
                return_overflowing_tokens=True)
sample_index = enc["overflow_to_sample_mapping"]   # window -> original document
```
Aggregate window predictions per document before computing metrics; never score windows as independent examples in the test metric.

## Class imbalance with Trainer
- First try threshold tuning and macro-F1 model selection (`metric_for_best_model="f1_macro"`).
- For weighted loss, subclass `Trainer` and override `compute_loss` to use `torch.nn.CrossEntropyLoss(weight=class_weights)`; the exact override signature varies by version, so copy it from the installed `Trainer`.
- Oversampling rare classes is an alternative; deduplicate before oversampling so copies do not leak across splits.

## Zero-shot classification via NLI
```python
from transformers import pipeline
zsc = pipeline("zero-shot-classification", model=nli_ckpt)
result = zsc(text, candidate_labels=["refund request", "technical issue", "praise"],
             hypothesis_template="This message is a {}.", multi_label=False)
```
- Accuracy depends strongly on label wording and the template; tune both on a small labelled validation set.
- Cost scales with the number of candidate labels (one forward pass per label).
- Use zero-shot to bootstrap labels, then fine-tune a classifier when enough labelled data exists.

Direct entailment scoring for a premise-hypothesis pair (read the label order from the config; it differs between checkpoints):
```python
import torch
from transformers import AutoTokenizer, AutoModelForSequenceClassification

nli_tok = AutoTokenizer.from_pretrained(nli_ckpt)
nli = AutoModelForSequenceClassification.from_pretrained(nli_ckpt).eval()
enc = nli_tok(premise, hypothesis, return_tensors="pt", truncation=True)
with torch.inference_mode():
    probs = nli(**enc).logits.softmax(-1)[0]
label_to_prob = {nli.config.id2label[i]: p.item() for i, p in enumerate(probs)}
```

## Multilingual checks
- Evaluate per language; never report only the pooled score.
- Check script handling (right-to-left text, combining characters, full-width forms) and apply consistent Unicode normalisation (NFC or NFKC as the tokenizer expects).
- Code-switching and transliterated text (for example a language written in Latin script) often degrade quality; include samples in evaluation.
- Cross-lingual transfer (train in one language, test in another) is useful when labels are scarce, but measure it rather than assume it.

## Saving and reloading
```python
trainer.save_model("artifacts/model")        # weights and config
tokenizer.save_pretrained("artifacts/model")  # tokenizer files alongside
# reload
tok = AutoTokenizer.from_pretrained("artifacts/model")
mdl = AutoModelForSequenceClassification.from_pretrained("artifacts/model")
```
Record the base checkpoint name and revision, library versions, `max_length`, truncation strategy and label mapping in the model card.

## Pre-flight checklist for a fine-tuning run
- [ ] Dataset columns match model inputs (`input_ids`, `attention_mask`, `labels`); extra text columns removed or ignored.
- [ ] Label ids are integers in range and match `id2label`.
- [ ] Short run on a small subset completes training and evaluation with finite loss.
- [ ] Mixed-precision flag matches hardware; batch size fits measured memory.
- [ ] Evaluation and save strategies aligned so the best checkpoint can be restored.
- [ ] Seeds set and recorded; output directory not shared with other runs.
