# Reproducibility, ethics and reporting

Procedures for pre-registration, computational reproducibility, ethical conduct and honest reporting, with specifics for software and AI experiments.

Freshness: verify library-specific determinism settings against the current documentation of the libraries in use; last reviewed 2026-12.

## 1. Pre-registration content

A pre-registration (public registry, internal repository commit, or signed document) should contain:

1. Title, investigators, date.
2. Primary research question and hypotheses with direction.
3. Design: conditions, assignment mechanism, blinding, duration.
4. Population, sampling frame, inclusion and exclusion criteria.
5. Sample size and justification; stopping rule.
6. Primary outcome with exact operational definition; secondary outcomes.
7. Data exclusion rules (outliers, failed attention checks, bot traffic) defined before seeing outcomes.
8. Analysis plan: estimator, model specification, covariates, handling of missing data, multiplicity policy, decision thresholds.
9. Planned robustness and sensitivity analyses.
10. Known risks and how deviations will be documented.

Time-stamp it immutably (for example a signed commit or tagged release) before outcome data are accessed. Later, report every deviation with reason and, where possible, results under both the planned and the revised analysis.

## 2. Computational reproducibility package

| Component | Minimum content |
|---|---|
| Code | Version-controlled repository at a tagged commit; single entry point to regenerate every figure and table |
| Data | Raw data or governed access path; checksums; data dictionary; derivation scripts from raw to analysed |
| Environment | Lock file with exact package versions; container image digest; OS, compiler, driver and hardware description |
| Randomness | Seeds for every generator used (language, numerical library, ML framework, data loader workers) |
| Configuration | All parameters in files, not shell history; record of the command lines run |
| Outputs | Raw per-item results, logs, and the final aggregated numbers with expected tolerances |
| Documentation | README describing steps, expected runtime and resources, and known nondeterminism |

### Determinism checklist for ML experiments
- Seed Python `random`, NumPy (prefer an explicit `numpy.random.Generator` passed through code), and the framework RNG.
- Seed or fix data-loader worker initialisation and shuffling order.
- In PyTorch, `torch.use_deterministic_algorithms(True)` switches operations to deterministic implementations where they exist and raises an error for operations that have none; disabling cuDNN benchmark auto-selection (`torch.backends.cudnn.benchmark = False`) avoids run-to-run algorithm changes. Some CUDA operations additionally require the `CUBLAS_WORKSPACE_CONFIG` environment variable. Determinism may reduce speed.
- Bitwise identical results are not guaranteed across library releases, platforms, or CPU versus GPU, and batched versus per-item computations can differ in the last bits. State tolerances instead of expecting exact equality across environments.
- When determinism is impractical, quantify variability across several seeds and report mean and spread.

### Verification of the package
1. Fresh clone on a clean machine or container.
2. Run the entry point with no manual steps.
3. Compare outputs with recorded values within declared tolerance.
4. Record who ran it, when and on what environment.

## 3. Software and AI experiment specifics

- **Baseline discipline**: compare against the strongest reasonable baseline, tuned with the same budget as the treatment. A weak or untuned baseline exaggerates gains.
- **Same conditions**: identical data, hardware, batch size, precision settings, warm-up and load for baseline and treatment; interleave runs to cancel drift (thermal throttling, background load, caching).
- **Repetitions**: multiple runs per condition; report distribution, not best run.
- **Data partitioning**: split before any preprocessing; learn transforms only on training data (pipeline objects help); keep a final test set untouched until the end; check for duplicates and near-duplicates across splits; for time-dependent data, split by time.
- **Contamination**: for pretrained models, check whether evaluation items could have appeared in pretraining data; prefer fresh or private items for headline claims.
- **Ablations**: remove one component at a time to attribute improvement; report interactions when components only help together.
- **Hyperparameter search accounting**: report the search space and number of trials for every system compared.
- **Metric choice**: the metric must match the decision (for example calibrated probabilities when they drive thresholds); report several when trade-offs exist.
- **Performance benchmarks**: control CPU frequency scaling, isolate the machine, pin versions, separate cold and warm results, and report percentiles with confidence intervals.

## 4. Ethics and consent

### Principles to operationalise
- Respect for persons: informed, voluntary consent; ability to withdraw.
- Beneficence: risks minimised and justified by expected benefit.
- Justice: fair selection of participants; burdens and benefits not concentrated on one group.

### Practical steps
1. Determine whether formal ethics review is required (institutional policy, law, funder requirements, journal requirements). Product experiments on users may still need privacy and legal review even without academic ethics review.
2. Write consent material in plain language: purpose, procedures, risks, benefits, data use, retention, sharing, withdrawal, contact.
3. Avoid deception unless approved and followed by debriefing.
4. Minimise data: collect only what the analysis plan uses; separate identifiers; de-identify or pseudonymise; define retention and deletion.
5. Protect vulnerable participants (minors, employees evaluated by their managers, patients) with additional safeguards.
6. Define stopping rules for unexpected harm and a route to report adverse events.
7. Before releasing data, assess re-identification risk (small cells, quasi-identifiers, free text) and apply suppression, aggregation or controlled access.

## 5. Reporting limitations honestly

A useful limitations section:
- Names the specific threats that remain (from the validity register), not generic disclaimers.
- States the direction in which each threat would bias the result, if known.
- Quantifies where possible (sensitivity analysis, bounds, achieved power).
- States the boundary of generalisation (population, setting, time, system versions).
- Lists deviations from the pre-registered plan.
- Distinguishes confirmatory from exploratory findings.
- Avoids causal language for associational designs and avoids "proves".

### Language calibration

| Evidence | Appropriate phrasing |
|---|---|
| Single well-powered randomised experiment, pre-registered | "caused an increase of X (95% CI ...)" within the studied population |
| Quasi-experiment with checked assumptions | "is consistent with an effect of X, assuming ..." |
| Observational association | "was associated with ..." |
| Exploratory subgroup finding | "an exploratory analysis suggested ...; requires confirmation" |
| Non-significant, wide interval | "the study could not distinguish between ... and ..." |

## 6. Reporting structure

1. Summary with the decision-relevant result and its certainty.
2. Background and question.
3. Methods: design, participants or systems, measures, procedure, analysis plan, deviations.
4. Results: sample flow, descriptives, primary analysis with uncertainty, secondary and exploratory analyses clearly labelled.
5. Limitations and threats.
6. Conclusion within the bounds of the design.
7. Availability of data, code and materials.
