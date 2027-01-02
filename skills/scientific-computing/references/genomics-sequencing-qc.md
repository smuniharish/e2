# Genomics and sequencing analysis QC

Quality gates, provenance and escalation rules for next-generation sequencing (NGS) analyses: raw-read QC, reference consistency, bulk RNA-seq, chromatin assays, germline, somatic and UMI variant calling, amplicon and shotgun microbiome work, and single-cell RNA-seq. It is tool-neutral: named tools are examples of the kind of step, not endorsements. Numeric cut-offs depend on the assay, organism, kit and annotation; take them from the current assay standard or your laboratory's validated thresholds, not from this page. Statistical design questions route to `statistical-analysis` and `research-methodology`. Last reviewed 2027-01.

**Research use only.** Nothing here makes a workflow fit for clinical, diagnostic or patient-management use (section 11).

## 1. Provenance and raw data
- Keep raw inputs (FASTQ, BCL, unaligned BAM/CRAM) read-only and checksummed; every derived file is regenerated from them by recorded code.
- **Read-retention ledger:** each filtering step (adapter or primer trimming, quality filtering, host removal, deduplication, mapping-quality filter, chimera removal, cell filtering) reports input count, output count and percentage retained per sample. Large unexplained losses stop the pipeline for review.
- Record per run: pipeline version or commit, container or environment lock, tool versions and parameters, reference build and annotation version, database versions, sample sheet and run identifiers.
- Sample metadata (condition, batch, sex, tissue, library kit, lane, date) is validated against the sample sheet before analysis; mismatches are errors, not warnings.

## 2. Raw-read QC and duplication by assay type
- Review per-base quality, adapter content, GC distribution, overrepresented sequences and duplication per sample and per lane, aggregated across samples to spot outliers.
- Interpret duplication and overrepresented sequences by assay type. Generic QC thresholds assume a diverse, unenriched library; they routinely warn or fail on data where high duplication is expected:
  | Assay | Expected high duplication or overrepresentation because |
  |---|---|
  | RNA-seq | Highly expressed transcripts yield many identical reads |
  | Amplicon (16S, ITS, targeted PCR panels) | Every read starts at the same primer site |
  | ChIP-seq, CUT&RUN, CUT&Tag | Enrichment concentrates reads; low-input libraries have limited complexity |
  | Small RNA | Few abundant species dominate |
  | UMI panels | Duplicates are intended and collapsed into families (section 7) |
  | Whole-genome DNA | High duplication usually means low library complexity or over-amplification: investigate |
- Identify overrepresented sequences (adapters, primers, rRNA, PhiX, poly-A, contaminant organisms) before deciding whether to trim, filter or accept them.

## 3. Reference build and annotation consistency
- **Never mix genome builds** (for example GRCh37/hg19 with GRCh38/hg38) or chromosome naming styles within an analysis. Check that the reference FASTA, index, annotation (GTF/GFF), target or bait BED files, blacklists, known-variant resources and any downstream databases all use the same build and contig names; liftover is an explicit, recorded step with its failure count reported.
- Carry target-region BED files (exome, panel, amplicon) through every step that depends on them: coverage, variant calling, QC metrics and reporting.
- Record reference build, patch or release, annotation source and version, blacklist version and database versions in every output header or manifest.

## 4. Bulk RNA-seq
**Counts QC:**
- Verify library strandedness empirically (for example from read orientation over known genes) and check it matches the quantification setting; a mismatch silently loses or mis-assigns reads.
- Confirm the annotation version matches the reference build used for alignment or quantification.
- Report per sample before modelling: library size, mapping or pseudo-alignment rate, assigned-read rate, rRNA and mitochondrial fraction, gene-body coverage, and sample clustering (PCA, correlation heatmap) to find outliers, swaps and batch effects. Outlier removal requires a recorded reason, not just an awkward result.

**Differential expression:**
- **Should:** Write the design formula and a contrast manifest (each comparison, numerator, denominator, covariates and batch terms) before fitting models; record changes to it with reasons.
- Model raw counts with a count-based method; do not feed normalised or transformed values into a method that expects counts. Collapse technical replicates; do not treat them as biological replicates.
- **Replication:** contrasts without biological replicates in each group cannot estimate within-group variability. Refuse them for confirmatory claims, or label results clearly as exploratory and hypothesis-generating.
- Do not filter genes using information about the contrast (for example keeping genes that look different between groups); independent filtering must be blind to condition labels.
- Report effect size (log fold change, shrunken where appropriate for ranking and visualisation) with multiplicity-adjusted significance (for example Benjamini-Hochberg adjusted p-values), the number of genes tested and the threshold used.

## 5. Chromatin assays: ATAC-seq, ChIP-seq, CUT&RUN and CUT&Tag
- **Fragment-size distribution:** ATAC libraries should show a nucleosome-free peak and nucleosomal periodicity (mononucleosome and larger); loss of this pattern signals over- or under-digestion or degraded material.
- **Enrichment metrics:** TSS or promoter enrichment, fraction of reads in peaks (FRiP), and library complexity (non-redundant fraction, PCR bottleneck coefficients). Threshold values depend on the annotation and assay standard used; state the standard.
- **Controls:** ChIP-seq peak calls use a matched input or control from the same cell type, build and sequencing depth range; CUT&RUN and CUT&Tag use appropriate controls (for example IgG or untargeted samples) and account for their lower background.
- **Replicate reproducibility:** use at least two biological replicates and assess concordance with a reproducibility framework (for example IDR or overlap-based consistency); report unreplicated results as such.
- Remove blacklisted regions and state the blacklist version.
- Record the peak caller, version and parameters (peak type narrow or broad, thresholds, control usage, fragment-size model).

## 6. Germline and somatic variant calling
**Sample identity and contamination (all DNA work):**
- Check sample identity before interpreting variants: genotype concordance with a fingerprint or prior genotyping, inferred sex versus recorded sex, relatedness in family or trio studies.
- Estimate cross-sample contamination and report it; high contamination invalidates low-allele-fraction calls.

**Germline:** apply calling and filtering within the target regions; report coverage metrics (mean, fraction of target above the required depth) and the filtering strategy; keep build and known-site resources consistent (section 3).

**Somatic:**
- **Should:** Validate tumour-normal pairing before somatic calling (genotype concordance shows both samples come from the same individual; check the normal is not tumour-contaminated) and stop on mismatch.
- Use the caller's contamination and artefact filters (for example orientation bias, panel-of-normals) and record them.
- **Tumour-only** outputs carry explicit caveats: germline variants cannot be fully separated from somatic, population-database filtering is incomplete, and variant allele fractions are confounded by purity and copy number.

## 7. UMI and duplex panel variants
The following is based on common practice rather than a single authoritative standard; confirm against the kit and pipeline documentation you use.
- Extract UMIs before alignment; group reads by UMI and position (allowing for UMI sequencing errors) and build consensus reads per family (single-strand, and duplex where the chemistry supports it).
- Report the family-size distribution; too many singletons mean under-sequencing, very large families mean over-sequencing or low input.
- Report the consensus depth actually achieved, not raw depth.
- Report a **limit of detection** (the minimum variant allele fraction detectable with stated sensitivity at the achieved consensus depth), derived from validation data or dilution series, and do not report calls below it as detected.

## 8. Amplicon microbiome (16S, 18S, ITS)
- Remove primer sequences before denoising or clustering and verify removal (primer occurrence after trimming should be negligible); report reads retained at each step (section 1).
- Include negative controls (extraction blanks, no-template PCR controls) and positive controls (mock communities) in every batch; use them to identify and, where justified, remove contaminant sequences, and report what was removed and how.
- Record the taxonomy reference database, version and classifier used with every taxonomy table.
- Treat low-biomass samples with particular caution; contamination can dominate.

## 9. Shotgun metagenomics
- Remove host reads against a stated host reference and report the host fraction removed per sample; host-removal also protects participant privacy, so retain only the non-host reads where consent requires it.
- Record the classification or profiling database and version (taxonomic and functional), because results change with database releases.
- Include negative and positive controls; report contamination checks and any reads assigned to likely contaminants or the kit background.

## 10. Single-cell RNA-seq QC
- Justify every QC threshold (total counts, genes detected, mitochondrial fraction, doublet score) from plotted per-sample distributions, preferring data-adaptive outlier rules (for example median absolute deviations) to fixed global numbers; keep the plots with the report.
- Report the number of cells removed by each filter, per sample; a filter removing a large share of one sample needs review, because low-quality cells can also be a real biological state.
- Flag uncertain cells and clusters (possible doublets, ambient-RNA-dominated, stressed or dying) and label unresolved clusters "unknown", rather than silently dropping them; low-quality cells can form artificial clusters if not handled.
- Keep count matrices sparse and process large datasets memory-safely (chunked or on-disk formats, avoiding dense conversions); record cell and gene counts at each step.

## 11. Clinical and regulated use
Research pipelines are not diagnostic tests. Any use for diagnosis, treatment selection, patient reporting or other clinical decisions requires a validated workflow under the applicable laboratory and regulatory framework and interpretation and sign-off by qualified professionals. Escalate such requests to `governance-risk-compliance` and `safety-critical-engineering` owners and the responsible laboratory director; do not produce clinical interpretations from research outputs.

## 12. Acceptance checks
- Raw inputs read-only and checksummed; read-retention ledger per step and sample.
- Build, annotation, blacklist and database versions recorded and consistent.
- Duplication and overrepresentation interpreted by assay type.
- RNA-seq: strandedness verified; sample QC reported before modelling; design formula and contrast manifest written; unreplicated contrasts refused or labelled exploratory; effect sizes with adjusted significance.
- Chromatin: fragment distribution, enrichment and replicate concordance reported; controls matched; peak parameters recorded.
- Variants: identity and contamination checked; tumour-normal pairing validated; tumour-only caveats stated; UMI family sizes and limit of detection reported.
- Microbiome: primer removal verified; negative controls used; host removal and database versions reported.
- Single-cell: thresholds justified by plots; cells removed per filter reported; uncertain cells flagged.
- No clinical interpretation without a validated workflow and qualified sign-off.
