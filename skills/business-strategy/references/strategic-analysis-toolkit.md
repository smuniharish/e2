# Strategic analysis toolkit

Templates for the diagnostic steps of the business-strategy workflow. Each tool must end with an implication for the options; a chart without a "so what" is not analysis.

## 1. Industry forces scoring
Score each pressure for the specific market (product scope and geography defined first) from 1 (weak pressure on profit) to 5 (strong pressure). Evidence is mandatory for every score.

| Force | Questions that drive the score | Typical evidence |
|---|---|---|
| Rivalry among existing competitors | Number and balance of rivals, growth rate, fixed-cost intensity, exit barriers, product differentiation, price transparency | Market share series, capacity utilization, price trends, promotion intensity |
| Threat of new entrants | Scale economies, capital needs, switching costs, access to channels, regulation and licensing, incumbent retaliation history | Entry and exit counts, licence requirements, minimum efficient scale |
| Buyer power | Buyer concentration, purchase volume share, switching cost, backward integration ability, price sensitivity | Top-customer revenue share, contract terms, churn after price changes |
| Supplier power | Supplier concentration, input uniqueness, switching cost, forward integration threat | Input cost share, sole-source items, supplier margins |
| Threat of substitutes | Price-performance of alternatives that meet the same need differently, buyer propensity to switch | Substitution rates, adjacent technology cost curves |
| Complements (optional) | Products that raise the value of the offering and who controls them | Attach rates, platform dependencies |

Reading the result:
- Average scores hide the real driver; name the one or two forces that most constrain profit and explain the mechanism.
- Forces change: record the direction of travel for each (rising, stable, falling) and what would change it.
- Link each strong force to an option implication (for example high buyer power suggests segment focus on smaller buyers, switching-cost creation or differentiation).

## 2. Resource and capability advantage test (VRIN)
List the candidate sources of advantage, then ask the four questions in order. Stop at the first "no".

| Resource or capability | Valuable (exploits opportunity or neutralises threat)? | Rare among current and potential rivals? | Costly to imitate (history, causal ambiguity, social complexity)? | No strategically equivalent substitute? | Organized to exploit? | Implication |
|---|---|---|---|---|---|---|
| Proprietary customer data set | yes | yes | partly (rivals can buy similar data) | no | yes | Temporary advantage; invest to deepen |
| Field service network | yes | no | n/a | n/a | yes | Competitive parity; do not build strategy on it |
| Regulatory licence | yes | yes | yes (time-bound process) | yes | partial | Potential sustained advantage; fix organisation gap |

Interpretation scale: not valuable = disadvantage; valuable only = parity; valuable and rare = temporary advantage; plus hard to imitate and non-substitutable = potentially sustained advantage. "Organized to exploit" checks whether processes, incentives and structure let the organization capture it.

## 3. Value chain and cost-driver map
1. List primary activities (inbound, operations, outbound, marketing and sales, service) and support activities (procurement, technology, people, infrastructure) as they actually run in the organization.
2. Allocate cost and headcount to each activity; mark which activities customers notice and value.
3. For each major cost, name its driver: scale, utilization of capacity, learning, product or channel complexity, location, policy choices, linkages with suppliers or customers.
4. Compare with the best-known competitor or benchmark where evidence exists; label estimates.
5. Implication: a cost-leadership choice requires winning on the dominant drivers; a differentiation choice requires that differentiating activities are ones customers value enough to pay for.

## 4. Scenario construction
1. Define the focal question and horizon (for example "Should we build our own distribution in the next five years?").
2. List external driving forces (political, economic, social, technological, environmental, legal) and rate each for impact and uncertainty.
3. Separate predetermined elements (high impact, low uncertainty; include them in every scenario) from critical uncertainties (high impact, high uncertainty).
4. Choose the two most independent critical uncertainties as axes of a two-by-two; name each quadrant with a memorable label and write a short, internally consistent narrative.
5. For each scenario, write signposts: observable indicators that would show it is unfolding, with thresholds.
6. Test every shortlisted option in every scenario (qualitatively and with scenario multipliers in the appraisal). Classify options as robust (acceptable everywhere), contingent (good in some), or a bet (good in one only).
7. Design adaptive moves: no-regret actions now, options to buy (pilots, partnerships, rights of first refusal), and triggers to exercise or abandon them.

Pitfalls: scenarios labelled best, base and worst (that is sensitivity, not scenarios); more than four scenarios; choosing axes that are correlated; treating one scenario as the forecast.

## 5. SWOT to action
A SWOT is a summary, not a method. Use it only after the analyses above and convert it into actions:

| | Opportunities | Threats |
|---|---|---|
| Strengths | Use strengths to pursue opportunities | Use strengths to blunt threats |
| Weaknesses | Fix weaknesses that block opportunities | Minimise exposure where weak and threatened |

Each cell should produce at most two candidate moves that feed the option longlist.

## 6. Coherence check
Read the recommended choice set across this grid. Every row must be "consistent" or have a fix.

| Element | Question | Consistent? |
|---|---|---|
| Target customer and need | Who exactly, and what job do they need done? | |
| Value proposition | Why would they choose us over the best alternative? | |
| Advantage source | Which VRIN-tested resource makes the proposition hard to copy? | |
| Activities and capabilities | Which activities must be excellent; which can be average or outsourced? | |
| Channels | Do channels reach the target and fit the price point? | |
| Economics | Do margins, scale and capital intensity support the price and cost position? | |
| Organization and incentives | Do structure, metrics and rewards drive the chosen behaviors? | |
| What we stop | Which segments, products or activities are exited or starved of funding? | |

## 7. Strategy cascade template
| Objective (outcome) | Leading indicator | Lagging indicator | Initiative | Owner | Budget | Capacity check | Gate or kill criterion | Review date |
|---|---|---|---|---|---|---|---|---|
| Grow share in segment X | Qualified pipeline in X | Revenue share in X | Segment-specific offer | Named executive | Approved amount | Confirmed with resource owner | Stop if win rate below agreed threshold after two quarters | Quarterly |

Keep three to five objectives; more dilutes focus. Each initiative appears in the portfolio register managed with `portfolio-management`.

## 8. OKR method

Objectives and key results (OKRs) translate strategy into a short list of outcomes for a period, usually a quarter, with annual objectives above them.

Quality rules:

1. **Objective:** qualitative, ambitious and directional; says what will be different and why it matters. Avoid "maintain" or "continue" wording, which signals business as usual rather than a priority.
2. **Key result:** measurable outcome with a baseline, a target and a date; it shows the objective was met. Activities and deliverables ("launch X", "hold 5 workshops") are tasks, not key results.
3. If no baseline exists, the first key result is to establish it, with the method and date. Allow at most one milestone-style key result per objective, and give it acceptance criteria.
   Sufficiency test: if every key result is met, is the objective clearly achieved? If not, a key result is missing.
4. Three to five objectives per team and about three key results each. More dilutes focus.
5. Pair each growth key result with a guardrail measure (quality, cost, customer harm) so it cannot be met by degrading something else.
6. Link each objective to a strategic choice in the cascade (section 7). An objective that links to nothing is either missing from the strategy or not a priority.
7. OKRs are visible across the organisation so teams can find dependencies. Each key result has one named owner; cross-team dependencies are acknowledged by the other team before the period starts.
   Cascade by contribution: a team writes key results for the part of a higher objective it can influence, rather than splitting a parent target arithmetically.
   Keep run-the-business health metrics (uptime, close accuracy, attrition) on a separate dashboard with thresholds; they become OKRs only when they need to change.
8. OKRs are not used to rate individual performance; linking them to pay or ratings encourages sandbagged targets.

Scoring and review cadence:

| When | Activity | Output |
|---|---|---|
| Before period | Draft, check against rules, resolve cross-team dependencies | Published OKRs with owners and baselines |
| Weekly or fortnightly | Update key-result progress and confidence; raise blockers | Status with a short note per key result |
| Mid-period | Re-plan actions; change a key result only if its premise proved wrong, and record why | Change log |
| End of period | Score each key result from 0.0 to 1.0 against its target; reflect on causes | Scores and lessons |

For ambitious (stretch) key results, a score around 0.6-0.7 is a reasonable outcome; consistently scoring 1.0 suggests targets were too safe, and consistently low scores suggest over-commitment or poor planning. Separate committed key results, which are expected to score 1.0, from stretch ones and label each.

**Should:** review the OKR set against the strategy at each period end and carry forward only what remains a priority.

## 9. External-shock transmission map

Use when an external event (interest-rate change, tariff, commodity price move, regulation, pandemic, conflict, technology shift) may affect the business. The aim is a causal map from shock to business effects, with evidence that would prove each link wrong.

1. **Define the shock:** what changed, size, date, expected persistence and the source of the information.
2. **List transmission channels.** For a monetary-policy shock, for example, central banks describe channels through market and bank interest rates, expectations, asset prices and exchange rates, the balance between saving and investment, and the supply of credit. Other shocks have their own channels: input costs, demand, supply availability, competitor behaviour, regulation, workforce.
3. **Trace first-order effects** on the business (cost of debt, input price, order volume) and **second-order effects** through customers, suppliers and competitors (customer budgets, supplier solvency, competitor pricing).
4. **Estimate lags and size** with ranges; effects of macroeconomic shocks typically arrive with long and variable delays.
5. **Add falsifying evidence and monitoring signals** for each link.
6. **State what is already reflected** in the current plan, budget, forecast, contracts, hedges or market prices, and what is not.

| Channel | First-order effect | Second-order effect | Lag | Size range | Evidence that would falsify | Monitoring signal and source | Already reflected in plan or price? |
|---|---|---|---|---|---|---|---|
| Bank lending rates | Floating-rate interest cost up | Customers delay capital purchases | 1-3 quarters | +0.4-0.8m interest | Lenders hold rates; pipeline conversion unchanged | Facility rate resets; pipeline stage-to-close rate | Interest yes (budget uses forward curve); demand no |
| Exchange rate | Imported component cost up | Competitors with local supply gain price advantage | 0-2 quarters | 2-4% COGS | Supplier absorbs change; hedges cover | Supplier price notices; hedge coverage report | Partly - 60% hedged |

**Should:** treat the map as a set of hypotheses; update it when monitoring signals move and route material financial effects to `financial-planning-analysis`.

**Should:** avoid predicting market prices; state only whether current plans and observable prices appear to include the effect, with the source.
