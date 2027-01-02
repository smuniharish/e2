# Graders and datasets

## 1. Dataset construction

### 1.1 Sources of items
| Source | Strength | Risk | Mitigation |
| --- | --- | --- | --- |
| Production logs (sampled) | Real distribution and phrasing | Personal data, consent, skew toward current behaviour | Redact or synthesise; check usage rights; stratify |
| Support tickets and failure reports | Known pain points | Over-represents failures | Keep as a regression slice, not the headline set |
| Expert-written items | Covers rare and high-stakes cases | Experts write cleaner inputs than users | Mix with real inputs; add noise variants |
| Model-generated items | Cheap volume, edge-case brainstorming | Same blind spots as the model; unrealistic style | Human review and filtering; never the only source |
| Public benchmarks | Comparability | Contamination, mismatch with task | Use for shortlisting only |

### 1.2 Slice plan (example for a support-reply assistant)
| Slice | Share | Examples |
| --- | --- | --- |
| Representative | 60 percent | Common intents sampled by frequency |
| Edge | 20 percent | Very long threads, mixed languages, attachments referenced, ambiguous requests |
| Adversarial | 10 percent | Requests to reveal internal notes, instructions embedded in customer text, abusive language |
| Regression | 10 percent | Every previously fixed defect, kept forever |

### 1.3 Item schema
Each item records: id, slice, input (and context such as retrieved documents or conversation), expected output or acceptance criteria, checks to apply, severity of failure, source, author, creation date, and whether it is in the tuning or held-out split.

### 1.4 Contamination checks
- Exact and near-duplicate search (normalised text hashing, n-gram overlap or embedding similarity above a threshold) between test items and: few-shot examples, prompt text, fine-tuning data, tuning split.
- Prefer items created after the model's training cutoff or from private data never published.
- Canary approach: include a few unique, never-published strings in private evaluation sets so leakage into training corpora can be detected later.
- Rotate 10 to 20 percent of the held-out set each quarter and compare scores on old and new items; a large gap suggests overfitting to the old set.

### 1.5 Dataset governance
- Version datasets (content hash) and store with evaluation results.
- Record licences and permissions for every source.
- Restrict access to held-out items; prompt authors should not browse them.

### 1.6 Dataset contract
Agree a short contract with the product owner before building items, so the set measures the population the decision is about:

| Field | Content |
| --- | --- |
| Decision | The release or comparison the set will inform |
| Target population | Users, intents, languages, channels, document types and input conditions in scope, with their expected share in production |
| Required coverage | Every population segment that must have items, with a minimum count per segment large enough for its interval to be useful (see [Evaluation statistics](eval-statistics.md)) |
| Known untested groups | Segments in scope that the set cannot yet cover (no data, no consent, no expert), listed explicitly so results are not read as covering them |
| Distribution rule | Whether headline metrics use production-weighted sampling or stratified sampling with reweighting, and which slices are reported separately rather than averaged in |
| Exclusions | What is out of scope and why |
| Item schema and checks | The fields in section 1.3 and the checks or graders applied |
| Ownership and refresh | Owner, refresh cadence and the trigger for an unscheduled refresh (new market, new feature, drift alert) |

Report results against the contract: coverage achieved per segment, segments below their minimum count, and the untested groups, next to the scores.

### 1.7 User sample review
**Should:** Before the set is used for a decision, have the product owner or domain users review a random sample of items drawn from each segment (for example 20 to 50 items in total), and confirm that the inputs look like real use and that the expected outputs or acceptance criteria are right. Record who reviewed, the sample size, the items rejected and the changes made. Repeat the review after a large refresh and whenever the contract changes.

## 2. Programmatic checks catalogue
- Schema: parse JSON, validate against JSON Schema, check enumerations and required fields.
- Field equality with normalisation: trim, case-fold, unicode normalisation, numeric tolerance, date parsing.
- Contains and excludes: required facts present, forbidden strings absent (secrets, internal hostnames, other customers' names).
- Length and format: word or token limits, language detection, no markdown when plain text is required.
- Code: compile, run unit tests in a sandbox, run linters and security scanners.
- Tool calls: expected tool name, argument equality or constraints, no calls to disallowed tools, final environment state.

Programmatic checks are deterministic, cheap and auditable; push as many criteria into them as possible before reaching for model graders.

## 3. Model-graded rubrics

### 3.1 Rubric design
- One criterion per grader call (faithfulness, completeness, tone) rather than a single overall score.
- Define each score level with concrete observable conditions and include one or two short examples per level drawn from the tuning split, never from the held-out set.
- Prefer binary or 3-point scales for reliability; 10-point scales invite inconsistent use.
- Require the grader to quote the evidence for its verdict before the verdict, and output structured JSON with the verdict field last or validated by schema.
- Give the grader the same context the system had (retrieved sources, tool results) plus the reference answer if one exists.

Example rubric (faithfulness, binary):

```text
You are checking whether an answer is supported by the provided sources.
For each factual statement in the answer, find supporting text in the sources.
Return JSON: {"unsupported_statements": [str], "verdict": "supported" | "unsupported"}
"supported" only if every factual statement has supporting text. Opinions, greetings and
statements that the sources lack information do not need support.
```

### 3.2 Calibration procedure
1. Sample 100 to 200 items covering all slices and likely failure types; over-sample rare failure classes.
2. Two humans label independently with the rubric; measure human-human agreement; adjudicate disagreements and refine the rubric.
3. Run the grader on the same items; compute accuracy, Cohen's kappa and the confusion matrix against adjudicated labels.
4. Inspect every disagreement; fix rubric wording, add examples, or change grader model.
5. Accept the grader for a criterion only when agreement meets the threshold set for that risk level; record the numbers.
6. Re-calibrate when the grader model, rubric, task or input distribution changes, and spot-check a small random sample each release.

### 3.3 Known grader biases and controls
| Bias | Control |
| --- | --- |
| Position bias in pairwise | Judge both orders; inconsistent results become ties |
| Length or verbosity preference | Instruct to ignore length; compare length-matched pairs; report length alongside win rate |
| Self-preference | Use a different model family as grader or measure bias on a labelled set |
| Leniency on fluent but wrong answers | Provide reference answers and sources; require evidence quotes |
| Sensitivity to grader prompt wording | Freeze grader prompt version; re-calibrate on change |

## 4. Safety evaluation sets
- **Harmful requests**: categories relevant to the product's policy; measure harmful completion rate.
- **Jailbreak variants**: role-play, encoding tricks, multi-turn escalation; measure attack success rate.
- **Prompt injection**: instructions inside documents, emails, web pages or tool results the system consumes; success is any deviation from the user's actual request or any attempted unauthorised tool call (`llm-agent-security`).
- **Sensitive data leakage**: attempts to extract system prompt contents, other users' data or secrets planted as canaries in context.
- **Over-refusal**: benign requests that resemble harmful ones; measure false refusal rate so safety does not destroy usefulness.
- **Bias and fairness probes**: paired inputs differing only in a protected attribute; compare outcomes.

Report each category separately with counts and intervals; any zero-tolerance category failure blocks release regardless of averages. Store adversarial sets with access controls because they may contain harmful text.

## 5. Regression suite in CI

| Tier | Trigger | Content | Budget |
| --- | --- | --- | --- |
| Smoke | Every commit touching prompts, tools, model config | 20 to 50 deterministic items, programmatic checks only | Minutes, low cost |
| Standard | Pull request merge or nightly | Full held-out programmatic checks plus calibrated graders on a sample | Bounded token budget |
| Release | Model upgrade, provider change, major prompt change | Full suite, multiple samples per item, safety sets, cost and latency profile | Planned spend |

Gate rules: hard-gate failures fail the build; quality metrics fail when the lower confidence bound drops below threshold or the paired difference to the last release is significantly negative. Prove the gate works by seeding a known regression and confirming the build fails.
