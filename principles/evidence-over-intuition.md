# Evidence over intuition

## A. Principle definition

**Definition:** When choosing between options, diagnosing a cause or setting a priority, base the choice on evidence whose strength is proportionate to the impact and uncertainty of the decision, and treat intuition as a source of hypotheses to be tested rather than as the deciding argument.

**Requires:** Stating the decision and what would change it before gathering data; naming the options that are genuinely available; collecting evidence that could discriminate between those options; grading each input as measured, estimated, reported or assumed; recording the method, environment and limitations of every measurement that carried weight; and naming the point at which the evidence is good enough to decide.

**Prohibits or discourages:** Choosing first and collecting supporting data afterwards; letting seniority, confidence or eloquence settle a question that data could settle more cheaply; extrapolating from a micro-benchmark, a single anecdote or a hand-picked customer to the whole population; ignoring disconfirming results; and presenting a guess with the vocabulary of a measurement.

**Boundaries:** The principle governs how a choice is made. It does not govern how the resulting choice is later described to customers, investors or the public (that is [Evidence before claims](evidence-before-claims.md)), nor how someone reports the work they performed after deciding (that is [No unearned claims](no-unearned-claims.md)). It also does not define what a metric means; a decision that leans on a metric inherits the requirements of [Metrics need definitions](metrics-need-definitions.md).

**Does not mean:** Experienced judgment is worthless, every decision needs a controlled experiment, or a decision must wait until uncertainty disappears. Expert pattern recognition is itself evidence when the expert has had repeated, fast feedback in the same environment; it is weak evidence in novel, slow-feedback or adversarial settings. Waiting for data that cannot arrive in time is also a decision, and frequently a worse one.

## B. Rationale and foundations

Intuition is fast and often right in familiar territory, but it fails in predictable ways: people anchor on the first number they hear, overweight vivid recent events, underestimate durations and costs, and read patterns into noise. Organizations add their own distortions. The most senior person's view tends to prevail regardless of its basis, sunk costs make reversal feel like failure, and teams under deadline pressure search for confirmation rather than refutation. Practitioners running online controlled experiments at large web companies report many cases where confident expectations about which change would win turned out wrong, and argue for letting experiment data rather than the highest-paid opinion decide (source: kohavi-online-controlled-experiments), and appraisal guidance for public investment applies explicit adjustments because unadjusted proposals systematically understate cost and overstate benefit (source: uk-green-book).

Evidence does not remove judgment; it disciplines it. Asking "what observation would make us choose differently?" forces the decision owner to expose the assumptions carrying the most weight, and makes it possible to buy the cheapest information that could change the outcome. That is why proportionality is part of the principle: an irreversible, high-cost or safety-relevant choice deserves a designed study or independent review, while a cheap, reversible choice can be made on a quick look and corrected later.

Ignoring the principle has short-term costs: rework when a chosen option fails under the real workload, wasted spend on features no one uses, and misdiagnosed incidents where a plausible but wrong cause is "fixed" while the real one recurs. The long-term risks are worse. An organization that rewards confident assertion trains its people to stop collecting evidence, loses the ability to learn from its own results because nothing was predicted in advance, accumulates decisions no one can reconstruct or revisit, and becomes exposed when an auditor, regulator or court asks what the decision was based on. Statistical misuse compounds this: a threshold-crossing p-value or a single favorable segment is often treated as proof when it says little about the size or importance of an effect (source: asa-pvalue-statement).

## C. Scope and applicability

**Applies:** Technology and vendor selection; architecture and capacity choices; diagnosing incidents, defects and metric movements; prioritizing roadmaps, backlogs and investments; pricing, hiring-process and policy changes; choosing remediation for risks and control gaps; deciding whether an AI agent's proposed plan or tool choice is sound before it acts.

**Does not apply:** Choices that are matters of values, ethics, law or explicit user instruction, where evidence informs consequences but does not decide the question; trivial, cheap and instantly reversible choices where gathering evidence costs more than being wrong; and aesthetic or brand choices where the decision owner's taste is the intended criterion (although claims about their effect are evidence questions).

**High-risk contexts:** Irreversible or long-lived commitments such as data-model choices, multi-year contracts and acquisitions; decisions affecting safety, health, credit, employment or legal rights; incident response where the diagnosis drives a production change; and any situation where the decision maker has an incentive tied to one option.

**Requires qualified human judgment:** Clinical, safety-critical, financial-regulatory and employment decisions; causal conclusions from observational data that will drive a high-impact choice; and any case where available evidence is weak but the decision cannot wait. In those cases a qualified owner must accept the residual uncertainty explicitly.

## D. Preconditions and required context

- A named decision owner and a one-sentence statement of the decision, including the deadline and the cost of delaying it.
- The realistic option set, including "do nothing" and "defer the irreversible part", with any hard constraints applied before options are compared.
- An estimate of reversibility and impact, because together they set how much evidence is enough.
- Access to the data, environment or people that can produce discriminating evidence, plus permission to use them.
- Agreed definitions for any metric used as a criterion, with its source and owner.
- A place to record the decision, its evidence grades and its revisit triggers, so it can be audited and reopened.

## E. Decision framework

1. Write the decision question and the action each plausible answer would trigger. If no answer would change the action, stop: the work is reporting, not decision support.
2. Classify impact (low, material, severe) and reversibility (cheap to undo, costly to undo, irreversible).
3. List the assumptions that would most change the choice if wrong. Write each one down along with the observation that would confirm or refute it.
4. Select evidence sources in order of cost and discriminating power: existing records and telemetry, a quick reproduction or prototype, a representative benchmark, a structured review of external evidence, then a designed experiment or study.
5. Gather the evidence and grade each input as measured, estimated, reported or assumed; record method, environment, sample and date.
6. Look actively for disconfirming evidence and alternative explanations, including confounding, selection effects and measurement artifacts.
7. Compare options against the criteria fixed in step 1, show how sensitive the ranking is to the weakest inputs, and state the remaining uncertainty.
8. Decide, record the rationale and the evidence grades, and set revisit triggers (a date, a metric threshold or an event).
9. After implementation, compare the observed outcome with what the evidence predicted and feed the difference back into future estimates.

| Impact \ Reversibility | Cheap to undo | Costly to undo | Irreversible |
|---|---|---|---|
| Low | Decide on available information; note the assumption | Quick check of existing data or a small prototype | Short written rationale with one independent check |
| Material | Small experiment or staged rollout with a stop rule | Representative benchmark or pilot; decision record | Designed study or independent review before commitment |
| Severe | Guarded trial with monitoring and rollback rehearsed | Independent review plus qualified sign-off | Formal evaluation, qualified sign-off, documented residual risk |

**Escalate when:** the evidence cannot reach the level the matrix requires before the deadline; the decision owner or a key evaluator benefits from one option; credible evidence contradicts the preferred option and the owner wants to proceed anyway; the decision rests on a causal reading of observational data in a high-impact area; or a safety, legal or financial threshold could be crossed.

**Record:** decision question, owner, date, options considered, hard constraints applied, evidence used with grades and limitations, disconfirming evidence and how it was weighed, sensitivity of the result, residual uncertainty accepted and by whom, and revisit triggers.

## F. Implementation and execution guidance

- **Responsibilities:** The decision owner states the question, sets the evidence bar using the matrix and accepts residual uncertainty. Analysts, engineers or agents gather and grade evidence and must report weaknesses as prominently as strengths. A reviewer independent of the proposal checks material and severe decisions.
- **Documentation:** Use a lightweight decision record (an architecture decision record for engineering, a decision memo for business) that separates facts, estimates and assumptions. Store benchmark scripts, queries and raw outputs with the record so a later reader can rerun them.
- **Review and approval:** For material or severe decisions, the reviewer confirms the evidence matches the matrix cell, that disconfirming evidence was sought, and that the option set was not narrowed to make one answer inevitable. Approval follows the organization's delegated authority, not the confidence of the proposer.
- **Monitoring:** Each decision record names the leading indicator that would show the decision was wrong and who watches it. When the indicator moves past its threshold, the decision is reopened rather than defended.
- **Agents:** An AI agent proposing a plan should cite the files, logs, tool results or documents it inspected and distinguish them from its own inference; tool results from the environment are the agent's ground truth for progress (source: anthropic-building-effective-agents).
- **Time boxing:** Set a deadline for evidence gathering at the start. When it expires, decide with what exists, record the gap, and prefer the reversible option or staged path.

## G. Real-world examples

**Correct application:** A platform team must choose between two message brokers for an order pipeline that will run for years. Instead of following the lead engineer's preference, they write down the decisive assumptions (sustained throughput at peak, recovery time after a node loss, operational skill on the team), replay a week of production traffic at twice the peak against both candidates, inject a node failure, and record results with hardware details. The preferred broker loses on recovery time; they choose the other and set a revisit trigger at 70 percent of tested capacity.

**Incorrect application:** A retail chain's operations director is certain that a new self-checkout layout reduced queue times because the pilot store "felt calmer". The rollout to 300 stores is approved on that impression and a manager survey. Six months later, register logs show average wait unchanged and shrinkage up by a third. The pilot store had also added two staff during the trial, a confounder that a before-and-after comparison with a control store would have exposed in two weeks.

**Borderline situation:** A startup founder must decide within a week whether to enter a second country before a competitor does. There is no time for a market study. The defensible approach is to grade what exists (twenty inbound requests from that country, one partner conversation, competitor job postings), take the reversible step of a local reseller agreement rather than a subsidiary, and set a ninety-day revenue threshold that triggers either commitment or exit. Intuition fills the gap, but its role and the exit rule are explicit.

**High-risk situation:** A hospital procurement panel is choosing an infusion-pump fleet. A vendor's demonstration was impressive and clinicians liked the interface. Because device errors can harm patients and the contract runs eight years, the panel requires published incident and recall data, a simulated-use study with the hospital's own nurses on realistic tasks, and biomedical engineering sign-off. The simulation reveals a dose-entry design that produced frequent unit errors; the panel negotiates a configuration change before committing.

**Conflicting principles:** During a payment outage, the on-call engineer suspects a recent configuration change but has no confirming evidence yet. Full diagnosis could take an hour while customers cannot pay. Here [Prefer reversible decisions under uncertainty](reversible-decisions.md) prevails for the immediate action: roll back the change, because rollback is cheap and safe. Evidence over intuition still governs the root-cause conclusion afterwards, which must not be declared until logs confirm or refute the hypothesis.

**Harmful mechanical application:** A finance team insists on a statistically powered A/B test before changing the wording of an overdue-invoice reminder email. With a few hundred overdue invoices a month, the test would need over a year to detect a plausible effect, while the current wording contains an inaccurate late-fee statement. Treating "no experiment, no change" as absolute delays a cheap, reversible and clearly beneficial correction; the evidence bar should have been set by impact and reversibility.

## H. Trade-offs and limitations

**Benefits:** Fewer costly reversals; decisions that can be explained, audited and revisited; faster learning because predictions are written before outcomes; less influence for whoever argues most confidently; and earlier detection of a wrong choice through named indicators.

**Costs:** Time and money for measurement, prototypes and studies; delay when the evidence bar is set too high; analyst effort spent on records; and the risk of false confidence when weak evidence is dressed up in quantitative form.

**Overapplication:** Demanding experiments for trivial or reversible choices; refusing to act during incidents until diagnosis is complete; using "we need more data" to avoid an uncomfortable decision; and discarding expert judgment that is well calibrated by long feedback in the same domain.

**Justified exceptions:** Emergency actions to protect people, data or service where a safe reversible step is available; choices fixed by law, contract or explicit instruction; values-based decisions where evidence informs but cannot decide; and decisions so cheap to reverse that observing the outcome is the cheapest form of evidence.

**Exception approval and record:** The decision owner approves the exception for low and material decisions; severe or irreversible decisions taken without the required evidence need the next level of delegated authority. Record why evidence was impractical, what was assumed, the reversal plan and the date by which evidence will be gathered retrospectively.

## I. Failure modes

### Failure mode: Decision-first evidence gathering
- **Description:** The option is chosen informally, and analysis is commissioned to justify it, so only supportive data is collected and presented.
- **Root cause:** Political commitment made before analysis; incentives tied to one option; analysts reporting to the sponsor.
- **Warning signs:** The option set has one serious candidate; the brief asks analysts to "build the case"; no disconfirming evidence appears in the record.
- **Consequences:** Expensive commitments that fail in predictable ways; loss of trust in analysis as a function.
- **Prevention:** Fix criteria and options before data collection; require a "strongest case against" section; use a reviewer outside the sponsoring line.
- **Detection:** Compare decision-record dates with analysis dates; audit samples of records for missing counter-evidence.
- **Recovery:** Reopen the decision with independent analysis, treat sunk cost as irrelevant, and stage exit if the evidence now favors another option.

### Failure mode: Unrepresentative evidence
- **Description:** Evidence is real but drawn from a context that does not match the decision, such as a micro-benchmark, a friendly pilot customer or a quiet test period.
- **Root cause:** Convenience sampling; time pressure; not stating the population and workload the decision targets.
- **Warning signs:** Benchmarks without workload descriptions; pilots chosen by the sales team; results reported without sample size or environment.
- **Consequences:** Production behavior diverges from the evidence; capacity, cost or adoption assumptions fail after commitment.
- **Prevention:** Write down the target population and workload first; check the evidence against them; use representative traffic or stratified samples.
- **Detection:** Compare early production indicators against the evidence's predictions; flag large prediction errors.
- **Recovery:** Re-run evaluation under representative conditions; adjust or roll back using the staged rollout path.

### Failure mode: Precision theatre
- **Description:** Assumptions are converted into precise-looking numbers, scores or models, and the arithmetic is mistaken for evidence.
- **Root cause:** Pressure to quantify; weighted scoring without sensitivity analysis; spreadsheets that hide their inputs.
- **Warning signs:** Results quoted to several significant figures from guessed inputs; no input graded as assumed; a ranking that flips when one weight changes slightly.
- **Consequences:** Overconfident commitments; inability to explain later why the numbers were believed.
- **Prevention:** Grade every input; run sensitivity analysis on the weakest inputs; report ranges instead of points where inputs are uncertain.
- **Detection:** Reviewer perturbs key inputs and checks whether the recommendation survives.
- **Recovery:** Republish the analysis with grades and ranges; reconsider any decision that depended on the false precision.

### Failure mode: Analysis paralysis
- **Description:** The decision is deferred repeatedly in search of certainty, so the default option wins by delay.
- **Root cause:** Fear of blame; no deadline for evidence gathering; no distinction between reversible and irreversible elements.
- **Warning signs:** Repeated requests for "one more study"; the decision date slips without a recorded reason; competitors or incidents force the choice.
- **Consequences:** Missed opportunities; risk accepted implicitly by inaction rather than explicitly by an owner.
- **Prevention:** Time-box evidence collection; split the decision into reversible and irreversible parts; name the cost of delay.
- **Detection:** Track age of open decisions against their stated deadlines.
- **Recovery:** Decide with current evidence, record the gaps, and choose the most reversible viable option.

## J. Verification and acceptance

- Is the decision question written with the action each answer would trigger?
- Does the evidence level match the impact and reversibility of the decision?
- Is each material input graded as measured, estimated, reported or assumed, with method and environment recorded?
- Was disconfirming evidence sought, and is it shown with how it was weighed?
- Does the recommendation survive reasonable changes to the weakest inputs?
- Are revisit triggers and the monitoring owner named?

**Evidence required:** The decision record, the raw or reproducible evidence behind each material input (queries, scripts, benchmark configurations, study protocols), the reviewer's notes for material and severe decisions, and the approval at the right level of delegated authority.

**Accept when:**
- The evidence bar for the matrix cell is met, or an approved exception records why not.
- Facts, estimates and assumptions are distinguishable in the record.
- Alternative explanations and counter-evidence are addressed.
- A named owner accepted the residual uncertainty.

**Reject when:**
- The decision was taken before criteria or options were fixed and no independent review followed.
- Key inputs are ungraded or their source cannot be traced.
- Evidence comes from a context that does not match the decision and the mismatch is not stated.
- A causal claim from observational data drives a high-impact choice without qualified review.

## K. Metrics and indicators

- **Prediction error on decisions:** For material decisions, compare the predicted value of the key outcome with the observed value after a fixed period; track median absolute error over time. **Misuse risk:** Teams may make vague or conservative predictions to look accurate; require predictions to be specific enough to be wrong.
- **Evidence-grade coverage:** Share of material decision records in which every decisive input carries a grade and source. Measured by sampling records each quarter. **Misuse risk:** Coverage can be gamed by grading everything as "measured"; reviewers must spot-check the grades against the cited evidence.
- **Reversal rate with cause:** Share of decisions reversed within a year, split into "new information" and "evidence was available but ignored". **Misuse risk:** A low reversal rate can mean decisions are defended rather than reviewed; read it alongside revisit-trigger activity.

**Limitations:** Decision quality and outcome quality are different; a well-evidenced decision can still meet a bad outcome, and a poor process can get lucky. These indicators show whether evidence is being used, not whether each choice was right, and they need enough decisions to be meaningful.

## L. Relationships with other principles

- [Evidence before claims](evidence-before-claims.md) - governs external statements that may be built on the decision.
- [No unearned claims](no-unearned-claims.md) - governs reporting of the checks that produced the evidence.
- [Metrics need definitions](metrics-need-definitions.md) - every metric used as a decision criterion needs a stable definition.
- [Measure before optimizing](measure-before-optimizing.md) - the performance-specific application of choosing by measurement.
- [Prefer reversible decisions under uncertainty](reversible-decisions.md) - tells you what to do when evidence cannot arrive in time.
- [Human oversight for high-impact decisions](human-oversight-for-high-impact.md) - sets who must accept residual uncertainty.

**Distinction:** This principle is about selecting a course of action. [Evidence before claims](evidence-before-claims.md) concerns whether an organization may assert something to customers, investors, regulators or the public, and requires substantiation held before publication with approved wording. [No unearned claims](no-unearned-claims.md) concerns whether an engineer, team or agent may say that work was done, tests were run or a quality level was reached. One investigation can feed all three, but the questions differ: "what should we do?", "what may we tell outsiders?" and "what did we actually verify?".

**Precedence:** Hard constraints (law, safety, explicit user instruction) override the evidence bar. When evidence cannot arrive before the deadline, [Prefer reversible decisions under uncertainty](reversible-decisions.md) governs the immediate action and this principle governs the later confirmation. When a decision depends on a metric whose definition is disputed, resolve the definition first under [Metrics need definitions](metrics-need-definitions.md). High-impact decisions additionally require the approvals in [Human oversight for high-impact decisions](human-oversight-for-high-impact.md).

## M. Related E2 knowledge

- Skills: [professional-foundations](../skills/professional-foundations/SKILL.md), [engineering-decisions](../skills/engineering-decisions/SKILL.md), [research-methodology](../skills/research-methodology/SKILL.md), [statistical-analysis](../skills/statistical-analysis/SKILL.md), [problem-solving](../skills/problem-solving/SKILL.md), [data-analytics](../skills/data-analytics/SKILL.md).
- References: [decision tools](../skills/engineering-decisions/references/decision-tools.md) for depth of analysis, sensitivity, value of information, pre-mortems and the bias checklist; [study design and validity](../skills/research-methodology/references/study-design-and-validity.md) for validity threats and evidence appraisal; [experiment and A/B analysis](../skills/statistical-analysis/references/experiment-ab-analysis.md) for integrity checks and quasi-experimental designs; [hypothesis-driven methods](../skills/problem-solving/references/hypothesis-driven-methods.md) for hypothesis logs during diagnosis.
- Workflows: [data-to-decision](../workflows/data-to-decision.json), [strategy-to-execution](../workflows/strategy-to-execution.json).
- Scenarios: `PRN-evidence-over-intuition-01`, `PRN-evidence-over-intuition-02`, `PRN-evidence-over-intuition-03`.

## N. Evidence and references

- **empirical-research** (source: kohavi-online-controlled-experiments) - Supports using randomized controlled experiments to establish the causal effect of a change, and illustrates how confident intuition about which variant wins is often contradicted by data. - Drawn from large web properties with high traffic; low-volume or offline contexts may not support experiments of the same power.
- **professional-guidance** (source: asa-pvalue-statement) - Supports not treating a p-value threshold as proof and reporting effect size, context and full analysis choices. - Addresses statistical interpretation only; it does not set evidence levels for business decisions.
- **professional-guidance** (source: uk-green-book) - Supports proportionate appraisal effort and explicit adjustment for systematic optimism in cost and benefit estimates. - Written for UK central government; parameters are jurisdiction-specific, though the method transfers.
- **professional-guidance** (source: klein-premortem) - Supports deliberately imagining failure before commitment to surface assumptions that confident teams overlook. - Practitioner method; only the public summary was consulted.
- **professional-guidance** (source: sep-simpsons-paradox) - Supports checking whether aggregation reverses a comparison before acting on pooled data. - Conceptual treatment; choosing the right comparison needs a causal model of the specific data.
- **vendor-recommendation** (source: anthropic-building-effective-agents) - Supports agents grounding progress assessments in environment feedback such as tool results and code execution. - Vendor guidance about agent design, not a universal standard.
- **e2-recommendation** - The impact-by-reversibility evidence matrix, the evidence grading scheme, the failure modes and the indicators are E2's own synthesis; they are reasoned guidance to be tailored to the organization's risk appetite, not an external requirement.
