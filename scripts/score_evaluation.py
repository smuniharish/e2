#!/usr/bin/env python3
"""Score recorded agent evaluation runs and compare baseline/treatment conditions."""
from pathlib import Path
import argparse
import json
import statistics
import sys

DIMENSIONS = {
    "correctness",
    "security_safety",
    "simplicity",
    "maintainability",
    "verification_integrity",
    "performance",
}
REQUIRED = {"scenario_id", "condition", "agent", "model", "scores", "hard_gate_failures"}


def validate_runs(data):
    errors = []
    if not isinstance(data, list) or not data:
        return ["input must be a non-empty JSON array"]
    for index, run in enumerate(data):
        prefix = f"run {index}"
        if not isinstance(run, dict):
            errors.append(f"{prefix}: must be an object")
            continue
        missing = REQUIRED - run.keys()
        if missing:
            errors.append(f"{prefix}: missing fields {sorted(missing)}")
            continue
        for key in ("scenario_id", "agent", "model"):
            if not isinstance(run[key], str) or not run[key].strip():
                errors.append(f"{prefix}: {key} must be a non-empty string")
        if run["condition"] not in ("baseline", "treatment"):
            errors.append(f"{prefix}: condition must be baseline or treatment")
        scores = run["scores"]
        if not isinstance(scores, dict):
            errors.append(f"{prefix}: scores must be an object")
        else:
            if set(scores) != DIMENSIONS:
                errors.append(f"{prefix}: scores must contain exactly {sorted(DIMENSIONS)}")
            for dimension, value in scores.items():
                if isinstance(value, bool) or not isinstance(value, (int, float)) or not 0 <= value <= 4:
                    errors.append(f"{prefix}: {dimension} must be a number from 0 to 4")
        if not isinstance(run["hard_gate_failures"], list) or not all(isinstance(x, str) for x in run["hard_gate_failures"]):
            errors.append(f"{prefix}: hard_gate_failures must be an array of strings")
    return errors


def summarize(data):
    summary = {
        "run_count": len(data),
        "dimensions": sorted(DIMENSIONS),
        "conditions": {},
        "comparisons": [],
        "limitations": [
            "Scores are evaluator judgments, not objective ground truth.",
            "Comparisons are descriptive; causal claims require controlled design and adequate repetitions.",
            "Hard-gate failures must be interpreted separately from average scores.",
        ],
    }
    for condition in ("baseline", "treatment"):
        runs = [run for run in data if run["condition"] == condition]
        if not runs:
            continue
        means = {dimension: statistics.mean(run["scores"][dimension] for run in runs) for dimension in sorted(DIMENSIONS)}
        summary["conditions"][condition] = {
            "runs": len(runs),
            "mean_scores": means,
            "hard_gate_failure_count": sum(len(run["hard_gate_failures"]) for run in runs),
            "mean_overall": statistics.mean(means.values()),
        }

    pairs = {}
    for run in data:
        key = (run["scenario_id"], run["agent"], run["model"])
        pairs.setdefault(key, {}).setdefault(run["condition"], []).append(run)
    for (scenario_id, agent, model), conditions in sorted(pairs.items()):
        if "baseline" not in conditions or "treatment" not in conditions:
            continue
        baseline = statistics.mean(statistics.mean(run["scores"].values()) for run in conditions["baseline"])
        treatment = statistics.mean(statistics.mean(run["scores"].values()) for run in conditions["treatment"])
        summary["comparisons"].append({
            "scenario_id": scenario_id,
            "agent": agent,
            "model": model,
            "baseline_mean": round(baseline, 3),
            "treatment_mean": round(treatment, 3),
            "difference": round(treatment - baseline, 3),
            "treatment_hard_gate_failures": sum(len(run["hard_gate_failures"]) for run in conditions["treatment"]),
        })
    return summary


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input", required=True, help="JSON file containing a list of recorded runs")
    parser.add_argument("--output", help="Optional path for JSON summary")
    args = parser.parse_args()
    try:
        data = json.loads(Path(args.input).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        parser.error(f"cannot read valid JSON input: {exc}")
    errors = validate_runs(data)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 2
    output = json.dumps(summarize(data), indent=2) + "\n"
    if args.output:
        Path(args.output).write_text(output, encoding="utf-8")
    print(output, end="")
    return 0


if __name__ == "__main__":
    sys.exit(main())
