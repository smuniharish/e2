# Captions, evaluation evidence and checklist reviews

Extends the WCAG checks with three things they do not cover: measurable caption quality, how much evidence supports which accessibility claim, and how to run a repeatable checklist review of UI code.

## 1. Caption and subtitle quality

WCAG requires captions for prerecorded (1.2.2) and live (1.2.4) audio in synchronised media but sets no numeric timing limits. Pick one house standard (a broadcaster guideline, a platform specification or a contractual spec), pin its version, and check against it.

### Parameters to fix in the house standard
| Parameter | What to set | Typical broadcaster value (example only) |
|---|---|---|
| Reading rate | words per minute or characters per second | around 160-180 words per minute for adult content; slower for children's content |
| Minimum cue duration | seconds per word, with an absolute floor | about 0.3 s per word |
| Line length | characters per line, or width of the safe region | fixed-width legacy formats use about 37 characters; online players are bounded by region width |
| Lines per cue | maximum lines | two is common |
| Gap between non-continuous cues | minimum gap or rule to close small gaps | around one second or more, otherwise close the gap |
| Synchronisation | maximum early or late offset against speech | appear no more than about 2 s late; do not linger long after speech ends |
| Shot changes | rule for cues near cuts | start on or respect shot changes; avoid a cue straddling a cut by a few frames |

### Frame-rate-aware checks
- **Should:** Convert all cue times to frames at the media's actual frame rate (including drop-frame rates) before checking durations, gaps and shot-change proximity. A gap that looks like 80 ms in a file may round to one or two frames and break the rule at low frame rates.
- Check the output format's timing resolution (timecode versus media time) so conversion does not shift cues across a shot change.

### Automated check in CI
A caption linter parses each caption file and reports, per cue: reading rate, duration, characters per line, line count, gap to neighbours and distance to the nearest shot change (when a shot list is available), with the failing rule and the cue number. Run it on every caption change and block release on rule failures; keep a short, reasoned waiver list.

### Fix order: retime before reword
1. **Retime** first - extend the cue into available silence, reduce gaps, or merge with a neighbouring cue - so the viewer keeps the words actually spoken.
2. **Re-break** lines at natural linguistic boundaries only after timing is right; do not rely on automatic line breaking.
3. **Reword** (condense) only when timing cannot be fixed, preserving meaning, speaker identification and important sound information. Record condensed cues so a reviewer can check meaning.

Also verify speaker identification, non-speech sound information, and that automatic captions have been human-corrected before release.

## 2. Coverage matrix and evidence adequacy

### Coverage matrix
Build a matrix before testing so gaps are visible:
- **Rows:** scope items - critical journeys, templates, reusable components and distinct states (error, empty, loading, modal open).
- **Columns:** check methods - automated rules engine, manual keyboard, manual visual (zoom, reflow, spacing, contrast on states), each screen reader and browser pair in the supported set, speech input or switch where relevant, and user testing with disabled people.
- **Cells:** not applicable, not done, pass, fail (finding ID), with date and versions.

### Sampling
- Define scope, explore the product to identify common and essential functionality, page types, technologies and states, then select a representative sample plus every page in a complete process. Evaluate complete processes end to end; a sampled page implies evaluating everything it needs to work.
- For re-evaluation, replace part of the sample with new pages so fixes are not tuned only to the pages previously tested.

### Evidence tiers
| Tier | Evidence | Supports |
|---|---|---|
| 1 | Automated scan results only | "No detectable violations for the scanned rules"; never a conformance claim |
| 2 | Tier 1 plus manual keyboard, visual and semantic checks of the sample | Finding lists and remediation priorities |
| 3 | Tier 2 plus assistive-technology runs across the supported matrix on every complete process | A documented conformance evaluation of the defined scope |
| 4 | Tier 3 plus testing with disabled users | Confidence about real-world usability, not only conformance |

**Should:** State the tier and the matrix with every accessibility status. A whole-product conformance statement needs a defined scope, a representative sample evaluated at tier 3, and a record of what was not evaluated. Evaluations done during development are useful for fixing issues but are not a substitute for an evaluation of the finished product.

### Design-intent records
Where designs specify accessibility intent (heading levels, accessible names, focus order, reading order, announcements), verify the built UI against the record during runtime and assistive-technology probes and report mismatches as findings, not as design notes.

## 3. Checklist-based UI code review

For reviewing a change or a component library against a written checklist (the WCAG catalogues in this skill or a team design-system checklist):
1. **Pin the source.** Record the checklist name and version (for example WCAG 2.2, a dated design-system checklist, or a commit of the team's checklist) at the top of the review.
2. **Walk the checklist against the diff.** For each item, mark pass, fail or not applicable for the files touched; do not invent items not in the pinned source - put them in a separate "other observations" list.
3. **Write findings concisely** in a consistent form: `path/to/file.tsx:42 - [criterion or checklist item] - problem - suggested fix`. One finding per line; group repeated instances with a count.
4. **Separate static from runtime.** Code review can show missing labels or wrong roles; keyboard behaviour, announcements and contrast on states still need runtime checks, which go into the coverage matrix.
5. **Close** with counts by severity and the pinned source version, so a later review can compare like with like.
