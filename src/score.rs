//! Score recorded agent evaluation runs and compare baseline and treatment conditions.
use crate::util::list;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

const DIMENSIONS: [&str; 6] = [
    "correctness",
    "maintainability",
    "performance",
    "security_safety",
    "simplicity",
    "verification_integrity",
];
const REQUIRED: [&str; 6] = [
    "agent",
    "condition",
    "hard_gate_failures",
    "model",
    "scenario_id",
    "scores",
];

fn mean(values: impl IntoIterator<Item = f64>) -> f64 {
    let (sum, count) = values
        .into_iter()
        .fold((0.0, 0usize), |(s, c), v| (s + v, c + 1));
    sum / count as f64
}

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn score(run: &Value, dimension: &str) -> f64 {
    run["scores"][dimension].as_f64().unwrap_or(0.0)
}

fn run_mean(run: &Value) -> f64 {
    mean(
        run["scores"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(_, v)| v.as_f64()),
    )
}

fn gate_failures(runs: &[&Value]) -> usize {
    runs.iter()
        .map(|r| r["hard_gate_failures"].as_array().map_or(0, Vec::len))
        .sum()
}

pub fn validate(data: &Value) -> Vec<String> {
    let Some(runs) = data.as_array().filter(|a| !a.is_empty()) else {
        return vec!["input must be a non-empty JSON array".into()];
    };
    let mut errors = Vec::new();
    for (index, run) in runs.iter().enumerate() {
        let prefix = format!("run {index}");
        let Some(object) = run.as_object() else {
            errors.push(format!("{prefix}: must be an object"));
            continue;
        };
        let missing: Vec<&str> = REQUIRED
            .into_iter()
            .filter(|k| !object.contains_key(*k))
            .collect();
        if !missing.is_empty() {
            errors.push(format!("{prefix}: missing fields {}", list(&missing)));
            continue;
        }
        for key in ["scenario_id", "agent", "model"] {
            if !object[key].as_str().is_some_and(|s| !s.trim().is_empty()) {
                errors.push(format!("{prefix}: {key} must be a non-empty string"));
            }
        }
        if !matches!(object["condition"].as_str(), Some("baseline" | "treatment")) {
            errors.push(format!("{prefix}: condition must be baseline or treatment"));
        }
        match object["scores"].as_object() {
            None => errors.push(format!("{prefix}: scores must be an object")),
            Some(scores) => {
                let mut keys: Vec<&str> = scores.keys().map(String::as_str).collect();
                keys.sort();
                if keys != DIMENSIONS {
                    errors.push(format!(
                        "{prefix}: scores must contain exactly {}",
                        list(DIMENSIONS)
                    ));
                }
                for (dimension, value) in scores {
                    if !value.as_f64().is_some_and(|v| (0.0..=4.0).contains(&v)) {
                        errors.push(format!(
                            "{prefix}: {dimension} must be a number from 0 to 4"
                        ));
                    }
                }
            }
        }
        let gates_ok = object["hard_gate_failures"]
            .as_array()
            .is_some_and(|a| a.iter().all(Value::is_string));
        if !gates_ok {
            errors.push(format!(
                "{prefix}: hard_gate_failures must be an array of strings"
            ));
        }
    }
    errors
}

pub fn summarize(data: &Value) -> Value {
    let runs: Vec<&Value> = data
        .as_array()
        .map(|a| a.iter().collect())
        .unwrap_or_default();
    let mut conditions = Map::new();
    for condition in ["baseline", "treatment"] {
        let selected: Vec<&Value> = runs
            .iter()
            .copied()
            .filter(|r| r["condition"] == condition)
            .collect();
        if selected.is_empty() {
            continue;
        }
        let means: Map<String, Value> = DIMENSIONS
            .iter()
            .map(|d| {
                (
                    d.to_string(),
                    json!(mean(selected.iter().map(|r| score(r, d)))),
                )
            })
            .collect();
        let overall = mean(means.values().filter_map(Value::as_f64));
        conditions.insert(
            condition.into(),
            json!({
                "runs": selected.len(),
                "mean_scores": means,
                "hard_gate_failure_count": gate_failures(&selected),
                "mean_overall": overall,
            }),
        );
    }

    let mut pairs: BTreeMap<(String, String, String), BTreeMap<String, Vec<&Value>>> =
        BTreeMap::new();
    for run in &runs {
        let key = |k: &str| run[k].as_str().unwrap_or_default().to_string();
        pairs
            .entry((key("scenario_id"), key("agent"), key("model")))
            .or_default()
            .entry(key("condition"))
            .or_default()
            .push(run);
    }
    let mut comparisons = Vec::new();
    for ((scenario_id, agent, model), by_condition) in &pairs {
        let (Some(base), Some(treat)) =
            (by_condition.get("baseline"), by_condition.get("treatment"))
        else {
            continue;
        };
        let baseline = mean(base.iter().map(|r| run_mean(r)));
        let treatment = mean(treat.iter().map(|r| run_mean(r)));
        comparisons.push(json!({
            "scenario_id": scenario_id,
            "agent": agent,
            "model": model,
            "baseline_mean": round3(baseline),
            "treatment_mean": round3(treatment),
            "difference": round3(treatment - baseline),
            "treatment_hard_gate_failures": gate_failures(treat),
        }));
    }
    json!({
        "run_count": runs.len(),
        "dimensions": DIMENSIONS,
        "conditions": conditions,
        "comparisons": comparisons,
        "limitations": [
            "Scores are evaluator judgments, not objective ground truth.",
            "Comparisons are descriptive; causal claims require controlled design and adequate repetitions.",
            "Hard-gate failures must be interpreted separately from average scores."
        ],
    })
}
