# Data And Ml Lifecycle

# Data and ML lifecycle controls

## Data
Record source, owner, purpose, schema, quality expectations, sensitivity, lineage, retention, consent/lawful basis where applicable and deletion behavior. Test malformed, missing, duplicated, late and skewed data.

## Modeling
Define target and prediction time; prevent leakage; use deployment-realistic splits; establish simple baselines; select metrics that reflect decision costs; evaluate calibration, subgroup behavior and uncertainty.

## Operations
Version data, code, parameters and model artifacts. Validate training-serving parity, latency, throughput, cost, drift, rollback and retraining controls. Keep human override and incident processes where model outputs affect consequential decisions.

A model score alone is not evidence that the deployed decision system is safe, fair, reliable or useful.
