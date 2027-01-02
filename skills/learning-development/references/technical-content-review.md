# Technical content review

A checklist for reviewing technical learning material (courses, tutorials, workshops, labs) before release and at each revision. Run it alongside the evaluation design in [Evaluation levels](evaluation-levels.md).

## 1. Code and commands

- [ ] **Every code sample and command has been run** in a clean environment that matches the stated prerequisites, and the recorded output matches what the material shows.
- [ ] Versions of languages, libraries, tools and services are stated, and the date of the last successful run is recorded.
- [ ] Samples are complete enough to run, or clearly marked as fragments with a link to the full version.
- [ ] Samples follow safe practice: no hard-coded secrets, no disabled security checks without an explanation, example data only.
- [ ] Automated runs (notebook execution, doc tests, CI on the sample repository) are in place for material that will be maintained.

## 2. Exercises

- [ ] Each exercise states its objective and links to the learning objective it practises.
- [ ] **Starter code or a starting state** is provided, so learners spend time on the skill, not set-up.
- [ ] **Steps** are numbered, with checkpoints that let learners confirm they are on track.
- [ ] **A worked solution** exists, has been run, and explains why, not only what.
- [ ] Expected time and difficulty are stated and checked with at least one pilot learner.

## 3. Prerequisites and progression

- [ ] **Prerequisites are explicit:** prior knowledge, accounts, hardware, software and permissions, with links to material that covers each gap.
- [ ] **Progression is explicit:** modules build from simpler to more complex, each new concept is introduced before use, and there is a stated path through optional modules.
- [ ] Terms are defined on first use, and a glossary exists for longer material.
- [ ] Assessments test the stated objectives at the stated level.

## 4. Substance and accessibility

- [ ] **Flag link-collection "courses":** material that mainly lists external links, without explanation, exercises or assessment, is a reading list, not a course. Either add instruction and practice or relabel it.
- [ ] Facts and version-specific claims are checked against current primary documentation.
- [ ] Media have captions or transcripts, images have alternative text, and code is presented as text, not only as images.
- [ ] An owner and a review date are set so content is re-run when dependencies change.

## 5. Review record

| Item | Result (pass / fix / not applicable) | Evidence (run log, reviewer, date) | Owner | Fix due |
|---|---|---|---|---|
