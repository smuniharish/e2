# Visual critique, maps and notebooks

Three review aids for analytical output: a structured critique checklist for charts, rules for deciding whether and how to map data, and notebook practice so shared results are reproducible. Last reviewed 2027-01.

## 1. Visual critique checklist
Run this before publishing any chart or dashboard view.

**Encoding effectiveness.** Quantitative comparisons are read most accurately from position on a common scale, then length, then angle or slope, then area, then colour intensity. Use position or length for the comparison that matters; reserve colour for categories or highlighting.

| Check | Pass when |
|---|---|
| Claim title | The title states the finding ("Churn doubled in the SMB segment after the price change"), not just the topic ("Churn by segment") |
| Key comparison | The comparison that supports the claim uses position or length on a shared axis |
| Direct labels | Series and categories are labelled on or next to the data; legends only when direct labels are impossible |
| Annotation | Events, definition changes and thresholds that explain the pattern are marked on the chart |
| Axes and scales | Bars start at zero; log scales labelled; consistent scales across small multiples; units stated |
| Clutter | No 3D, heavy gridlines, redundant legends or decorative elements |
| Uncertainty | Intervals, ranges or sample sizes shown where the claim depends on them |
| Default-visible versus interactive | Everything needed for the claim is visible without hovering or clicking; interactive detail is supplementary |
| Static-rendering test | Rendered at the target size (slide, email, mobile, print), the chart remains legible and the claim is still supported in a static screenshot |
| Source and definitions | Data source, as-of date and metric definition link shown |
| Accessibility | A non-visual path to the key insight exists (text summary stating the claim and key numbers, or an accessible data table); colour is not the only carrier of meaning; contrast and text alternatives follow `accessibility-engineering` |

## 2. Maps
### Is a map the right answer?
Use a map only when geographic position or adjacency matters to the question (spatial clusters, coverage, travel, regional spread). If the question is "which regions are highest?", a ranked bar chart is usually clearer, because large sparsely populated areas dominate a map visually regardless of their values.

### Choropleth rules
- **Normalise:** shade areas by a rate, share or density (per capita, per household, per square kilometre), never by raw counts, which mostly reproduce population.
- **State the classification scheme:** quantiles, equal intervals, natural breaks or manually chosen thresholds, with the number of classes and break values in the legend.
- Use a sequential palette for ordered data and a diverging palette only around a meaningful midpoint.
- Flag areas with small denominators, where rates are unstable; consider suppression or smoothing.

### Projection and symbols
- Choose a projection suited to the purpose: equal-area projections for comparing areas or densities; avoid Web Mercator for area comparisons at large extents because it inflates high-latitude areas.
- Points that overlap: cluster, bin (hexagons or grids), use transparency or jitter, and say which.
- Check symbol size and labels at every zoom level for multiscale maps; proportional symbols scale by area, not radius.

### Map ledger
**Should:** Record for every published map the data source and date, the coordinate reference system of the inputs and the projection used for display, boundary vintage, normalisation and classification scheme, and any suppression applied.

## 3. Notebooks
### Before sharing results
1. **Restart and run all** in a clean kernel; results shared from a notebook must come from a single top-to-bottom execution.
2. Check execution counts are sequential and no cell depends on a variable created in a deleted or out-of-order cell (hidden state).
3. Record the execution: environment (interpreter and key package versions or lock file), code commit, data snapshot or query date, and timestamp, at the top or bottom of the notebook.
4. Clear or reduce outputs containing personal or confidential data before sharing.

### Reader-facing structure
- **TL;DR:** the answer and its confidence, written last from the executed outputs.
- **Question and decision:** what the analysis is for.
- **Data:** sources, filters, grain, as-of dates and known quality issues.
- **Methods:** steps and assumptions.
- **Results:** figures and tables, each with a claim caption.
- **Takeaways and limitations:** conclusions tied to specific outputs, caveats and next steps.
Write conclusions only from outputs that are present in the executed notebook; update them when reruns change the numbers.

### Engineering hygiene
- Put parameters (dates, segments, thresholds) in a single parameters cell near the top so runs can be repeated or scheduled with different values.
- Keep heavy SQL in separate `.sql` files or a query module loaded by the notebook rather than long embedded strings, so it can be linted, reviewed and reused.
- Move reusable logic into modules with tests; the notebook narrates and calls them.
- Edit notebooks with notebook-aware tooling (the editor, or a library such as `nbformat`) rather than raw JSON edits; after any programmatic edit, validate the structure (for example with `nbformat.validate`) and re-execute.
- Use notebook-aware diffs or paired text formats in version control so reviews show code and prose changes.
- Execute notebooks non-interactively in CI or scheduled jobs (for example `jupyter nbconvert --to notebook --execute`) when they produce recurring outputs.

### Verification checklist
- [ ] Clean-kernel, top-to-bottom run completed; execution record (environment, commit, data date, timestamp) present.
- [ ] Execution counts sequential; no hidden-state dependencies.
- [ ] TL;DR and takeaways match the executed outputs.
- [ ] Parameters cell present; heavy SQL external.
- [ ] Structure validated after any programmatic edit.
- [ ] Sensitive outputs cleared.
