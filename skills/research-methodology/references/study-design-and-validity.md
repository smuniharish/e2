# Study design and validity

Implementation-level guidance for choosing designs, cataloguing validity threats, sampling, establishing measurement quality and appraising evidence.

## 1. Validity threat catalogue

### Internal validity (is the effect caused by the treatment?)

| Threat | What happens | Mitigation |
|---|---|---|
| Confounding | A third factor drives both exposure and outcome | Randomise; otherwise measure and adjust, match, or use a quasi-experimental design |
| Selection | Groups differ before treatment | Random assignment; check baseline balance; stratify |
| History | An external event coincides with treatment | Concurrent control group; record events during the window |
| Maturation and trends | Units change over time regardless of treatment | Concurrent control; interrupted time series with pre-trend |
| Testing and learning | Being measured changes later measurements | Control group measured identically; counterbalance order |
| Instrumentation | Measurement changes during the study (logging, rubric, rater drift) | Freeze instruments; monitor rater agreement; version metrics |
| Regression to the mean | Units selected for extreme values move toward average | Control group drawn from the same extreme selection |
| Attrition | Dropout differs by condition | Track flow per arm; intention-to-treat analysis; sensitivity bounds |
| Contamination and interference | Control receives some treatment or arms interact | Cluster assignment; isolate environments |
| Experimenter expectancy | Investigator influences outcomes or ratings | Blinding; automated measurement; scripted procedures |

### External validity (does it generalise?)

| Threat | Mitigation |
|---|---|
| Unrepresentative sample (internal users, one region, one benchmark) | Sample from the target population; stratify; replicate in new settings |
| Artificial setting (lab, synthetic load) | Field trials; production shadow traffic; state the boundary |
| Interaction of treatment with time or context | Repeat across periods; report conditions |
| Benchmark overfitting | Held-out or fresh benchmarks; report on several |

### Construct validity (do measures capture the concept?)

| Threat | Mitigation |
|---|---|
| Inadequate definition of the construct | Write a conceptual definition before choosing measures |
| Mono-operation bias (single measure) | Multiple measures triangulating the construct |
| Proxy gaming (Goodhart) | Monitor counter-metrics; validate proxy against direct assessment |
| Novelty or Hawthorne effects | Longer exposure; unobtrusive measurement |
| Treatment not as intended (fidelity) | Verify treatment delivery and exposure logs |

### Statistical conclusion validity (is the inference sound?)

| Threat | Mitigation |
|---|---|
| Low power | Power analysis from minimum important effect |
| Multiple testing and fishing | Pre-registration; multiplicity correction |
| Violated assumptions | Robust methods; diagnostics (see `statistical-analysis`) |
| Unreliable measures | Improve reliability; report it |
| Wrong unit of analysis | Analyse at randomisation unit or use cluster methods |

## 2. Sampling procedures

1. Define the target population (who or what the conclusion is about).
2. Identify the sampling frame (the list or mechanism you can actually draw from) and document gaps between frame and population.
3. Choose a method:
   - Simple random: every unit equally likely; easy analysis.
   - Stratified: sample within strata (region, plan tier, device); guarantees subgroup coverage; weight back to population shares.
   - Cluster: sample groups (teams, schools, servers); cheaper; needs cluster-aware analysis; effective sample size shrinks with intra-cluster correlation.
   - Systematic: every k-th unit; beware periodicity in the list.
   - Purposive, snowball, theoretical: for qualitative depth; not for prevalence estimates.
4. Size it: power analysis for quantitative estimation or testing; for qualitative interviews, plan for saturation (no new themes in successive interviews) and report how saturation was judged.
5. Record response and participation rates and compare responders with non-responders on known attributes.

Design effect for cluster sampling: DEFF = 1 + (m - 1) ICC, where m is average cluster size and ICC the intra-cluster correlation. Effective sample size = n / DEFF.

## 3. Measurement quality

### Reliability
- **Test-retest**: correlation of repeated measurements on stable units.
- **Inter-rater**: Cohen's kappa for two raters on categorical labels; Fleiss' kappa or Krippendorff's alpha for more raters or missing ratings; intraclass correlation for continuous ratings. Kappa corrects for chance agreement, which raw percent agreement does not.
- **Internal consistency**: Cronbach's alpha for multi-item scales (assumes items measure one construct; high alpha does not prove unidimensionality).
- **Computational repeatability**: variance of a metric across repeated runs with identical inputs; it bounds the smallest detectable change.

### Validity of measures
- **Content validity**: items cover the construct's domain (expert review).
- **Criterion validity**: correlates with a trusted external standard (concurrent or predictive).
- **Convergent and discriminant validity**: correlates with related measures and not with unrelated ones.

### Practical steps
1. Pilot instruments on a small sample.
2. Write a rating rubric with anchored examples for each score level.
3. Train raters, then measure agreement on a calibration set before main collection.
4. Blind raters to condition and to each other's scores.
5. Re-check agreement periodically to detect drift.

## 4. Literature review protocol

1. Define the review question using a structured frame (population, intervention or exposure, comparison, outcome, and context or setting).
2. Specify inclusion and exclusion criteria (study types, dates, languages, settings) before searching.
3. Choose databases and sources, including grey literature and preprints where relevant; record exact search strings and dates.
4. Screen titles and abstracts, then full texts; two independent screeners for high-stakes reviews; record reasons for exclusion and a flow count.
5. Extract data into a fixed template (design, sample, measures, effect sizes, uncertainty, funding, risk of bias).
6. Appraise risk of bias per study using a structured checklist suited to the design.
7. Synthesise: narrative synthesis when studies are heterogeneous; meta-analysis only when designs, populations and outcomes are comparable, with heterogeneity quantified.
8. Grade overall certainty considering risk of bias, inconsistency, indirectness, imprecision and publication bias.
9. Report the flow, the evidence table and the certainty, including gaps.

A rapid review may shorten steps but must say which steps were shortened.

## 5. Evidence appraisal checklist

- Question and design fit: could this design answer this question?
- Assignment: random, concealed allocation, or credible quasi-experimental identification?
- Baseline comparability and handling of confounders.
- Blinding of participants, operators and assessors.
- Completeness of outcome data and handling of attrition.
- Pre-specified versus selectively reported outcomes.
- Measurement validity and reliability.
- Precision: interval width relative to the important effect.
- Consistency with other studies; replication.
- Applicability to your population and setting.
- Conflicts of interest and incentives.

Benchmarks, vendor reports and blog posts are evidence too; apply the same checklist. A vendor benchmark without environment details, variance or raw results is weak evidence.

## 6. Qualitative and mixed methods essentials

- Use semi-structured interview guides with neutral, open questions; avoid leading prompts.
- Record, transcribe and code systematically (codebook with definitions, examples and boundaries); use two coders on a subset and reconcile.
- Thematic analysis moves from codes to themes with traceable supporting excerpts.
- Report reflexivity: who the researchers are and how their position could influence interpretation.
- In mixed methods, decide the integration point (design, data collection, analysis or interpretation) and show how strands confirm, expand or contradict each other.

## 7. Claim-evidence maps

A claim-evidence map lays out what is known about one question: the position being tested, the evidence for and against it, and the gaps. Evidence mapping has no single standard method, so state the method used (search scope, inclusion rules, how evidence was rated) in the map itself.

### Structure

1. **Position:** one falsifiable statement ("Feature X reduces onboarding time for small teams"), with the population, outcome and time frame. State what evidence would refute it.
2. **Nodes:** sub-claims and evidence items. Each evidence item records the source, a bounded locator (page, section, table, figure, timestamp or line range), the source date and access date, a short excerpt or paraphrase, the study type and a quality rating from the appraisal checklist (section 5).
3. **Typed edges** from evidence to claim, one type per edge:

| Edge type | Meaning |
|---|---|
| supports | The evidence makes the claim more likely |
| contradicts | The evidence makes the claim less likely |
| qualifies | The evidence limits the claim's scope (population, conditions) |
| depends-on | The claim holds only if another claim holds |
| duplicates | Evidence derived from the same underlying data as another item |

4. **Counterevidence section (required):** every contradicting or qualifying item, with its strength, even when the position survives.
5. **Unknowns section (required):** questions with no or weak evidence, and what study would resolve them.

### Integrity checks

- Every claim has at least one incoming evidence edge or is listed as unknown.
- Every edge cites an evidence item with a locator and date; no orphan evidence.
- Items sharing underlying data are linked with `duplicates` and counted once when weighing support.
- The conclusion's strength matches the weight and quality of supporting evidence after counterevidence, not the count of sources.
- The map is dated and re-checked when new evidence appears.
