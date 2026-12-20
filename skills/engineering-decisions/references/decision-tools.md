# Decision tools

Practical tools for structuring a decision: a gated weighted matrix with sensitivity analysis, expected value and value of information, reversibility classification, a pre-mortem facilitation script and the decision-record lifecycle. Use the lightest tool that fits the stakes.

## 1. Choosing the depth of analysis

| Reversibility | Stakes | Depth |
| --- | --- | --- |
| Two-way door (cheap to undo within weeks) | low or medium | one paragraph note, decide now, monitor a leading indicator |
| Two-way door | high | short matrix, owner decides, explicit rollback plan |
| One-way door (data migrations, public contracts, vendor lock-in, hiring, regulatory commitments) | medium | full matrix, risk evaluation, decision record |
| One-way door | high | full workflow plus prototype or pilot, pre-mortem, independent review, accountable sign-off |

Questions for classifying reversibility: What would it cost (time, money, trust) to undo in six months? Does it create data, contracts, dependencies or expectations that outlive the code? Can part of it be made reversible by staging, abstraction or a pilot?

## 2. Gated weighted matrix with sensitivity analysis

Procedure:
1. Write gates as pass/fail statements derived from mandatory requirements. Apply them first.
2. Choose 4-7 criteria that discriminate between options; avoid overlapping criteria that double-count one concern.
3. Agree weights (summing to 1) before scoring; record who agreed.
4. Score each option 1-5 per criterion with a basis: measured, estimated or assumed.
5. Compute weighted totals; then vary each weight to find how far it must move to change the winner.
6. Treat a margin below about 10% of the scale, or a flip within plausible weight changes, as a close call.

```python
GATES = {
    "point-in-time recovery": {"A self-hosted": True, "B managed": True, "C distributed": True, "D key-value store": False},
    "EU data residency": {"A self-hosted": True, "B managed": True, "C distributed": True, "D key-value store": True},
}
WEIGHTS = {"operability": 0.30, "reliability": 0.25, "cost": 0.20, "performance": 0.15, "familiarity": 0.10}
SCORES = {  # 1 (poor) .. 5 (excellent); basis recorded separately
    "A self-hosted": {"operability": 2, "reliability": 3, "cost": 5, "performance": 4, "familiarity": 5},
    "B managed": {"operability": 5, "reliability": 4, "cost": 3, "performance": 4, "familiarity": 4},
    "C distributed": {"operability": 4, "reliability": 5, "cost": 2, "performance": 3, "familiarity": 2},
    "D key-value store": {"operability": 5, "reliability": 4, "cost": 4, "performance": 5, "familiarity": 2},
}


def passing(options):
    return [o for o in options if all(GATES[g][o] for g in GATES)]


def totals(weights, options):
    s = sum(weights.values())
    return {o: round(sum(weights[c] * SCORES[o][c] for c in weights) / s, 3) for o in options}


def flip_point(criterion, options, winner):
    """Smallest multiplier on one weight (0.1 steps up to 6x) that changes the winner, or None."""
    for step in range(1, 61):
        m = step / 10
        w = dict(WEIGHTS, **{criterion: WEIGHTS[criterion] * m})
        t = totals(w, options)
        if max(t, key=t.get) != winner:
            return m
    return None


options = passing(SCORES)
assert "D key-value store" not in options  # eliminated by a gate, never scored
t = totals(WEIGHTS, options)
winner = max(t, key=t.get)
print("totals:", t, "winner:", winner)
assert winner == "B managed" and t["B managed"] == 4.1
for c in WEIGHTS:
    print(f"{c:12s} winner changes at weight x{flip_point(c, options, winner)}")
```

Reading the output: the winner changes only if operability is almost ignored (x0.1), cost weight rises about 2.7-fold, or reliability weight about 3.5-fold. If stakeholders consider any of those plausible, discuss it explicitly rather than trusting the totals. Note that option D would have scored highest if gates had been skipped - the reason gates come first.

## 3. Expected value and value of information

For decisions under uncertainty, list scenarios with probabilities and the outcome (cost, benefit or score) of each option in each scenario.

```python
SCENARIOS = {"traffic stays flat": 0.5, "traffic doubles": 0.35, "traffic x10": 0.15}
# Net value in thousands over three years (benefit minus cost), per option and scenario.
VALUE = {
    "scale up current": {"traffic stays flat": 300, "traffic doubles": 150, "traffic x10": -400},
    "re-architect now": {"traffic stays flat": 100, "traffic doubles": 200, "traffic x10": 500},
}


def expected(option):
    return sum(p * VALUE[option][s] for s, p in SCENARIOS.items())


ev = {o: expected(o) for o in VALUE}
best_without_info = max(ev.values())
# Perfect information: choose the best option in each scenario, then weight by probability.
ev_perfect = sum(p * max(VALUE[o][s] for o in VALUE) for s, p in SCENARIOS.items())
evpi = ev_perfect - best_without_info
print({o: round(v, 1) for o, v in ev.items()}, "EVPI:", round(evpi, 1))
assert round(ev["scale up current"], 1) == 142.5 and round(ev["re-architect now"], 1) == 195.0
assert round(evpi, 1) == 100.0
```

Interpretation:
- Expected values favour re-architecting (195 vs 142.5), but the flat-traffic scenario is most likely and favours scaling up.
- The expected value of perfect information (100) caps what any study of future traffic is worth. A two-week load-forecasting exercise costing 20 is worth doing if it can materially sharpen the probabilities; a study costing 150 is not.
- Real information is imperfect; its value is lower than EVPI. Use EVPI as a ceiling.
- Also consider risk tolerance: an option with a severe worst case (here -400) may be unacceptable even with acceptable expected value; that is a risk-appetite decision for the accountable owner.

## 4. Risk evaluation per option

For each option, list the top risks with likelihood (1-5), impact (1-5), detectability (how early you would notice), treatment (avoid, reduce, transfer, accept) and owner. Accepting a risk is a named person's decision, recorded with the residual level. Compare options by their worst unmitigated risks as well as by their totals.

## 5. Pre-mortem facilitation script (30-45 minutes)

1. Brief (2 min): describe the decision and the plan as if it is about to be committed.
2. Frame the failure (1 min): "It is twelve months from now. The decision was implemented and it has failed badly. Write down why."
3. Silent writing (5-7 min): each participant writes reasons independently; no discussion yet, to avoid anchoring on the most senior voice.
4. Round-robin (10-15 min): each person shares one reason per turn until all are listed; the facilitator records them without debate.
5. Cluster and rate (5-10 min): group similar reasons; rate each cluster on likelihood and impact.
6. Respond (10 min): for the top clusters decide mitigation, an early-warning signal, a change of plan, or explicit acceptance with an owner.
7. Record: add the clusters, ratings and responses to the decision record.

Variations for agent-run decisions: generate failure stories from several distinct perspectives (operations, security, finance, the end user, a competitor) and require each story to name a concrete mechanism; then check each story against evidence rather than treating it as fact.

## 6. Decision-record lifecycle

- **Proposed:** drafted for discussion; options and criteria visible.
- **Accepted:** decided; links to the code, design or ticket it governs.
- **Deprecated:** no longer recommended for new work but still in force for existing systems.
- **Superseded by DR-n:** replaced; the old record stays unchanged with a forward link.

Practices:
- Number records sequentially and never reuse numbers.
- Keep records short (one or two pages) and in version control next to the code they govern.
- Record the context at the time; future readers need to know what was believed, not what turned out true.
- Link revisit triggers to monitoring where possible (a cost alert, a capacity threshold).

## 7. Bias checklist

- Anchoring: was the first estimate or option given undue weight?
- Sunk cost: are past investments influencing a forward-looking choice?
- Confirmation: did we look for evidence against the favoured option?
- Availability: are we over-weighting a recent incident?
- Authority: did the most senior person speak first?
- Optimism: are estimates single-point and best-case? Prefer ranges.
- Status quo: was "keep the current state" evaluated on equal terms, including its ongoing costs?
