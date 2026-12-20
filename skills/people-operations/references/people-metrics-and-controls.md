# People metrics and controls

How to define people metrics so they are reproducible, how to reconcile them, and how to link people policies to testable controls.

## 1. Metric definition card
Every metric needs a card before it appears on a dashboard:

| Field | Content |
|---|---|
| Name and purpose | What decision it informs |
| Formula | Numerator, denominator, unit |
| Population | Entities, countries, worker categories included or excluded (for example, contractors excluded) |
| Period and snapshot rule | Month-end headcount, average of month-ends, rolling 12 months |
| Source system and owner | System of record and accountable data owner |
| Quality checks | Reconciliation, completeness, outlier rules |
| Privacy rule | Minimum cell size for breakdowns (for example, suppress groups under 5 or 10 people) |
| Caveats | Known biases and limits |

## 2. Core metric formulas

| Area | Metric | Formula (state period and population) |
|---|---|---|
| Composition | Headcount | Count of active workers at snapshot date |
| Composition | FTE | Sum of contracted hours / standard full-time hours |
| Costs | Total workforce cost | Gross pay + employer social contributions + benefits + contingent labour cost |
| Costs | Workforce cost ratio | Total workforce cost / operating expense (or revenue) |
| Productivity | Revenue or output per FTE | Revenue (or output units) / average FTE |
| Recruitment | Time to fill | Days from requisition approval to offer acceptance (median) |
| Recruitment | Quality of hire | Share of hires meeting performance expectations at 12 months, or retained at 12 months |
| Turnover | Annual turnover rate | Leavers in 12 months / average headcount over the same 12 months |
| Turnover | Voluntary turnover rate | Voluntary leavers / average headcount |
| Turnover | Early turnover | Leavers with under 12 months service / hires in the cohort |
| Mobility | Internal fill rate | Vacancies filled internally / total vacancies filled |
| Succession | Succession coverage | Critical roles with at least one ready successor / critical roles |
| Skills | Training hours per FTE | Formal learning hours / average FTE (pair with effectiveness measures) |
| Health and safety | Lost-time injury frequency | Lost-time injuries x 1,000,000 / hours worked (some organisations use 200,000; state the base) |
| Absence | Absence rate | Absence days (or hours) / scheduled working days (or hours) |
| Culture | Engagement index | Mean of agreed survey items; report response rate |
| Compliance | Grievances and disciplinary cases | Count and rate per 100 employees, with time to resolution |
| Diversity | Representation by level | Group headcount at level / total at level, where lawful to collect |

Worked turnover example: month-end headcounts over 12 months average 400; 60 leavers, 42 voluntary. Turnover = 60 / 400 = 15%; voluntary = 42 / 400 = 10.5%.

Pitfalls: using year-end headcount as denominator when headcount grew fast; counting internal transfers as leavers; mixing contractors in one place and not another; reporting averages hiding distributions.

## 3. Reconciliations (each period)
| Check | Compare | Tolerance and action |
|---|---|---|
| Headcount | HRIS active workers vs payroll paid workers | Explain every difference (unpaid leave, final pay timing, missing records) |
| Cost | Payroll register gross plus employer costs vs general ledger | Agree to the cent at entity level or explain timing |
| Positions | Filled + vacant positions vs approved budget | Unapproved positions escalated to budget owner |
| Org data | Each worker has one manager, entity, cost centre, job | Fix orphans and duplicates at source |
| Leavers | HR terminations vs identity and access deprovisioning | Any account active after leaving date escalated to security |

## 4. Policy-control matrix
Example rows:

| Obligation or policy | Risk | Control | Type | Owner | Frequency | Evidence | Test |
|---|---|---|---|---|---|---|---|
| Right-to-work verification (jurisdiction-specific) | Illegal employment | Document check before start date, recorded in HRIS | Preventive | HR operations | Every hire | Check record and date | Sample 25 hires per year; date before start |
| Pay within approved range | Inequity, cost overrun | System blocks offers outside range without approval | Preventive | Reward | Every offer | Approval log | Report of out-of-range offers vs approvals |
| Leaver access removal | Data loss | HR termination triggers automated deprovisioning | Preventive | IT / security | Every leaver | Deprovisioning log | Compare leaver list to active accounts monthly |
| Sensitive data access | Privacy breach | Role-based access to health and investigation data | Preventive | HR data owner | Continuous | Access list | Quarterly access review |
| Policy acknowledgement | Unaware employees | Annual acknowledgement in HRIS | Detective | HR operations | Annual | Completion report | Exceptions followed up |

Design guidance: prefer preventive and automated controls for high-impact risks; pair each detective control with a defined follow-up; keep evidence where an auditor can sample it.

## 5. HR data access model
| Data class | Examples | Default access |
|---|---|---|
| Directory | Name, title, manager, work contact | All employees |
| Employment | Contract, job, level, location, start date | HR, manager chain |
| Compensation | Salary, bonus, equity | Reward, payroll, manager chain (current pay only where policy allows) |
| Performance | Ratings, review text | Employee, manager chain, HR business partner |
| Sensitive or special category | Health, disability, union membership, ethnicity, religion, criminal records | Named case handlers only, separate store, logged access |
| Investigations | Allegations, statements, findings | Investigator, decision-maker, HR relations lead |

Controls: least privilege, joiner-mover-leaver for HR system access, quarterly reviews, export logging, masking in non-production environments, defined retention per class (retention periods are jurisdiction-specific; confirm locally).

## 6. Reporting outcomes by group
- Collect group data only where lawful, voluntary where required, and with a clear purpose.
- Compare outcomes (pay, ratings, promotions, exits) within comparable groups (same level and location).
- Use regression or matched comparisons with a statistician; raw gaps mix composition with treatment.
- Suppress small cells; never publish data that identifies an individual.
- Treat unexplained gaps as prompts to investigate the process, not as findings about individuals.

Freshness: external human capital reporting standards and disclosure rules evolve; last reviewed 2026-12.
