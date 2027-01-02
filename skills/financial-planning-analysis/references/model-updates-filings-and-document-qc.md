# Model updates, filings normalisation and document QC

Controls for three recurring tasks: updating an existing spreadsheet model with new actuals, building comparable series from external filings, and checking a deck or report before it circulates. They extend the model standards in [fpa-models-and-analysis.md](fpa-models-and-analysis.md).

## 1. Controlled model update

1. **Work on a copy.** Save the current released model unchanged; make the update in a new version with the next version number. Never edit the only copy.
2. **Map every input before changing it.** Build a source-to-cell map:

| Cell or named range | Item and period | Old value | New value | Source id (document, page or table, filing or system extract) | Treatment |
|---|---|---|---|---|---|

   Treatment labels: `as reported`, `adjusted` (say how), `derived` (show the formula from reported values), `estimate` (owner and basis), `carried forward` (not yet available).
3. **Write only to input cells.** Inputs live in one place; if the value belongs in a cell that currently holds a formula, stop and decide whether the model structure should change, rather than typing over the formula.
4. **Detect overwritten formulas.** Before release, compare the new version's formula map with the previous version: list every cell whose content changed from formula to constant, and every row where formulas are no longer consistent across periods. Each must be explained in the change log or reverted.
5. **Detect stale values.** Confirm calculation is set to automatic and force a full recalculation; check that external links resolve to the intended files and are refreshed; if values are read by a tool from a saved file, note that saved files can hold cached results from the last calculation, so recalculate and save before extracting. Check that totals and the master check cell still pass.
6. **Change log:** version, date, author, reviewer, each change (map row references), structural changes, checks run with results, and known limitations. A reviewer other than the author compares key outputs with the previous version and explains material movements before release.

## 2. Normalising external filings

- **Source per value.** Every number in a normalised series carries a source identifier precise enough to find it again: issuer, document type, filing or publication identifier (for example an accession number), period, page or table, and the date retrieved. Values from structured data feeds keep the feed's identifiers and units.
- **Keep conflicts.** The same item for the same period can appear in several documents (original filing, later comparative, amended or restated filing, press release). Record all of them, state which is used and why (for example "latest filed comparative, reflecting restatement"), and keep the others visible; never silently overwrite.
- **Units and periods:** record currency, scale (thousands, millions), sign and period basis (fiscal versus calendar, duration versus point in time); convert explicitly and log each conversion.
- **Comparability bridges.** When an issuer re-segments, redefines a KPI or restates prior periods, do not join the old and new series as if continuous. Either use the issuer's restated comparatives for overlapping periods, or show an explicit bridge (old basis, reconciling items, new basis) with its source; mark periods where no bridge exists as a break in series.
- **No back-solving.** Do not infer an undisclosed value by subtracting or solving from other disclosed numbers and then present it as reported. If a derived figure is genuinely needed, label it `derived`, show the arithmetic, state the assumptions (for example that the components are complete and on the same basis), and keep it out of anything presented as the issuer's figure.

## 3. Pre-circulation document QC

Check decks, board packs and reports before they leave the team, against the approved model or source, not against memory.

| Check | How |
|---|---|
| Repeated-number tie-out | List every number that appears more than once (headline, chart label, table, narrative, appendix) and confirm each occurrence matches the source and each other, allowing only stated rounding |
| Totals and percentages | Components sum to totals; percentages and growth rates recompute from the shown figures |
| Units and scale | Currency, scale and period are stated on every table and chart and match across pages |
| Chart axes | Axis starts, scales and units are consistent between comparable charts; truncated axes are disclosed; chart values agree with the table they illustrate |
| Footnotes and definitions | Every non-standard measure, adjustment, estimate and source has a footnote or definition; every footnote marker resolves |
| Dates and versions | Data-as-of date, version and period labels are current |
| Sensitive content | Distribution list matches classification; hidden sheets, comments, speaker notes and metadata are removed where required |

- **Severity:** `critical` (wrong number or statement that could change a decision or breach a disclosure rule), `major` (inconsistency a reader would notice or that undermines trust), `minor` (formatting or labelling).
- Separate **confirmed mismatches** (checked against source) from **needs review** (could not be verified, or judgement needed).
- End with a **circulation verdict**: `ready`, `ready after listed fixes` or `do not circulate`, with the open critical and major items.
- Record findings against a preserved copy of the original; make corrections in a new version so the reviewed and corrected versions can be compared.
