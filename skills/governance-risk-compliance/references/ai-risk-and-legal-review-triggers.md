# AI risk assessment and legal review triggers

Supports, but does not replace, legal advice. Regulatory classification is a legal judgement: a qualified human must review and sign every mapping below before it is relied on.

## 1. Legal review triggers for product and engineering changes
Publish this list where engineers work (contributing guide, pull-request template, release checklist) so the trigger is noticed at review time, not after launch.

| Change | Risk | Escalate to |
|---|---|---|
| New purpose for existing personal data, or a new data category | Purpose limitation, notice and lawful basis gaps | Privacy lead and counsel |
| Session replay, tracking pixels, fingerprinting or new analytics or advertising SDKs | Consent and interception rules; unexpected disclosure to third parties | Privacy lead and counsel |
| Features used by or directed at children, or age-gating changes | Child-specific privacy and safety duties | Counsel |
| Switching or adding an AI model provider or hosting region | Data transfer, retention and training-use terms; new subprocessor | Privacy lead, procurement, counsel |
| An AI agent or automation gains a new action with external effect (payments, messages, account changes, deletions) | Unauthorised action, consumer protection, liability | Product risk owner and counsel |
| Automated decisions affecting eligibility, pricing, employment or credit | Anti-discrimination, explanation and contestability duties | Counsel and the AI risk owner |
| Biometric, health, location or other sensitive data | Special-category rules | Privacy lead and counsel |
| Entering a new jurisdiction or sector | Local licensing, consumer and data rules | Counsel and compliance |
| Changes to terms, pricing, renewal or cancellation flows | Consumer protection and subscription rules | Counsel |
| Generated content shown to the public (chatbots, synthetic media) | Transparency and labelling duties | Counsel and the AI risk owner |

- **Should:** Record each trigger decision (who reviewed, date, outcome, conditions) with the change, and re-trigger when the conditions change.

## 2. AI system risk tiering
Tier each AI system by intended use, not by technique, and record the reasoning. The EU AI Act structure is a useful reference even outside the EU:

| Tier | Meaning | Typical handling |
|---|---|---|
| Prohibited | Practices the Act bans (for example harmful manipulation, social scoring, some biometric uses, emotion recognition in workplaces and education) | Do not build or deploy; escalate immediately |
| High risk | Safety components, and uses listed in the Act such as employment and worker management, education access, credit scoring and essential services, law enforcement, migration and justice | Risk management, data governance, logging, technical documentation, deployer information, human oversight, accuracy and robustness; conformity steps before market |
| Transparency | Chatbots, generated or manipulated content | Tell people they are interacting with AI; label synthetic content |
| Minimal | Other uses | Organisational policy only |

- **Should:** Have a qualified person review and sign the tier and its legal mapping, and record the Act's application dates in force at review time, because obligations phase in and have been amended.
- **Should:** Re-tier when the intended use, user population, autonomy or deployment region changes.

## 3. Per-characteristic assessment
Assess designs and code against each characteristic and report a status with evidence:

| Characteristic | Evidence expected | Status |
|---|---|---|
| Validity and reliability | Evaluation on data representative of use; error analysis by segment | PASS / PARTIAL / FAIL / NOT ASSESSED |
| Fairness and harmful bias | Group metrics, proxy review, counterfactual tests (see `classical-machine-learning`) | |
| Transparency and explainability | User disclosure, documentation, reasons for individual decisions where required | |
| Human oversight | Who can intervene, override or stop; evidence the control works | |
| Accountability | Named owner, decision log, incident route | |
| Privacy | Impact assessment, minimisation, retention (see `privacy-engineering`) | |
| Security and resilience | Threat model including model-specific attacks; abuse testing | |

PARTIAL means some evidence exists but a named gap remains; NOT ASSESSED is never reported as PASS. Map characteristics to the NIST AI RMF functions (govern, map, measure, manage) or to the organisation's chosen framework, one framework per review so findings are not double-counted.

## 4. AI impact assessment template
1. System and intended purpose; foreseeable misuse; who is affected (users, non-users, workers, groups).
2. Tier from section 2 with reviewer sign-off.
3. Benefits and the alternative without AI.
4. Harms to individuals, groups and society: likelihood, severity, reversibility, who bears them.
5. Characteristic results from section 3.
6. Threat overlay: prompt injection, data poisoning, model extraction and misuse scenarios from the threat model.
7. Controls, residual risk and acceptance by the accountable owner.
8. Monitoring: metrics, thresholds, incident triggers and review date.

Handoff: turn every FAIL, PARTIAL and unaccepted residual risk into a tracked backlog item with owner, due date and the evidence that will close it; link the items from the assessment and re-run the affected checks before closing them.
