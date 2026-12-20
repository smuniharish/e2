# Verification, validation and reproducible computational research

Procedures for establishing that computational results are correct, credible for their intended use and reproducible by others.

## 1. V&V plan template

Write this before production runs.

| Section | Content |
|---|---|
| Intended use | Decision or claim the results support; required accuracy for each quantity of interest (QoI) |
| Conceptual model | Physics or processes included and excluded; key assumptions; validity range |
| Mathematical model | Governing equations, boundary and initial conditions, constitutive relations, parameters with sources |
| Computational model | Discretisation, solvers, tolerances, software and versions |
| Code verification | Analytical cases, manufactured solutions, expected convergence orders, acceptance margins |
| Solution verification | Refinement plan (grids, timesteps, iterative tolerances), error estimator, acceptance as a fraction of required accuracy |
| Calibration | Parameters to be calibrated, data used, method, priors or bounds |
| Validation | Independent experiments or datasets, conditions, measurement uncertainty, validation metric, acceptance threshold |
| Uncertainty quantification | Uncertain inputs with distributions or bounds, propagation method, sensitivity analysis |
| Reproducibility | Environment capture, data management, provenance, review and archival |
| Roles | Who runs, who reviews independently, who accepts |

## 2. Verification hierarchy

1. **Software quality**: version control, code review, unit tests, static analysis, continuous integration.
2. **Code verification**: show each discretised operator converges at its theoretical order using manufactured or analytical solutions; include every boundary-condition type and coupling term.
3. **Solution verification** for each production result:
   - Iterative convergence: residuals reduced by several orders of magnitude and QoIs stable as tolerances tighten.
   - Discretisation error: three systematically refined grids or timesteps (constant refinement ratio, commonly 2); compute observed order and a Richardson-extrapolated estimate; report an error band.
   - Round-off: compare precisions for sensitive QoIs.
   - Statistical error (stochastic simulations): run independent replicates and report Monte Carlo standard error.
4. Accept when estimated numerical error is a small fraction of the required accuracy (for example under one tenth, stated in the plan).

## 3. Validation procedure

1. Select validation data independent from calibration data, at conditions covering the intended use, with documented measurement uncertainty.
2. Define the validation metric before comparing: for example difference between predicted and measured QoI with combined uncertainty, area between predicted and measured cumulative distributions, or normalised error across a set of points.
3. Run the model at the experimental conditions, including uncertainty in experimental inputs (boundary conditions, material properties).
4. Compute the metric and compare to the acceptance threshold from the plan.
5. Report agreement and disagreement; investigate disagreements as possible model-form error rather than tuning parameters until they vanish.
6. State the validated domain; predictions outside it are extrapolation and must be labelled as such.

Validation hierarchy: unit problems (single physics), benchmark cases, subsystem tests, full system. Lower levels isolate model-form errors that full-system comparisons can mask through compensating errors.

## 4. Uncertainty quantification steps

1. List uncertain inputs (parameters, boundary conditions, material properties, model choices) and classify each as aleatory (inherent variability, represent with distributions) or epistemic (lack of knowledge, represent with bounds or alternative models).
2. Screen for importance with a cheap method (one-at-a-time ranges or Morris elementary effects).
3. Propagate the important ones: Monte Carlo or Latin hypercube sampling; surrogate models (polynomial chaos, Gaussian processes) when runs are expensive, with surrogate accuracy checked on held-out runs.
4. Compute variance-based sensitivity indices (first-order and total Sobol indices) for ranking.
5. Combine input uncertainty with numerical error estimates and, where possible, model-form uncertainty from validation.
6. Report output distributions or intervals, not single values.

## 5. Reproducible computational research package

### Environment
- Language and library versions pinned in a lock file; container or environment image with digest.
- Compiler, flags (especially optimisation and fast-math), BLAS/LAPACK implementation, MPI or GPU driver versions recorded.
- Thread counts and process layout recorded, since reduction order and results can depend on them.

### Data
- Raw inputs immutable, stored with checksums and source description.
- Every derived dataset produced by a script from raw inputs; no manual edits.
- Large data referenced by persistent identifiers with checksums.

### Code and execution
- One command (workflow tool or script) regenerates all figures and tables from raw inputs.
- Configuration in version-controlled files; no parameters only on the command line.
- Seeds recorded per run; independent random streams per parallel worker.
- Nondeterministic kernels either disabled or their variability measured and reported.
- Provenance record written with each output (commit, dirty flag, config, input checksums, environment, seed, timestamps).

### Results
- Raw outputs retained alongside aggregated results.
- Expected values with tolerances stored for regression testing.

### Independent reproduction
- Someone other than the author runs the package from a clean environment and compares results within declared tolerances; record the outcome.

## 6. Determinism and tolerance policy

| Requirement | Approach |
|---|---|
| Bitwise identical reruns on the same machine | Fixed seeds, deterministic algorithms enabled, fixed thread count, disabled algorithm auto-tuning, pinned environment |
| Bitwise identical across machines | Usually impractical for floating-point heavy code; requires identical hardware, libraries and build; consider fixed-order reductions |
| Results equal within tolerance across environments | Tolerances derived from accuracy requirement and solution-verification error; tested in CI on more than one platform where feasible |
| Stochastic method with inherent variability | Multiple seeds; report mean and spread; compare distributions not single runs |

Deterministic modes in numerical and ML frameworks generally cost performance; document the decision.

## 7. Review checklist for computational results

- [ ] Intended use and accuracy requirement stated.
- [ ] Units consistent and checked at module boundaries.
- [ ] Code verification evidence for all operators and boundary types.
- [ ] Solution verification error estimates for every reported QoI.
- [ ] Calibration and validation data are disjoint.
- [ ] Validation metric and threshold set before comparison.
- [ ] Uncertainty propagated and sensitivity ranked.
- [ ] Validated domain stated; extrapolation labelled.
- [ ] Reproducibility package complete; independent reproduction recorded.
- [ ] Significant figures reported consistent with combined uncertainty.
- [ ] Limitations, assumptions and known model-form deficiencies disclosed.
