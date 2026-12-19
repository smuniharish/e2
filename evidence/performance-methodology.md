# Performance Methodology

# Performance methodology

## Define the question
Name the user-visible metric and target: latency distribution, throughput, startup time, memory ceiling, CPU, I/O, energy or cost per functional unit. State the workload and service conditions.

## Measurement design
- Representative data size, distribution, concurrency and request mix.
- Hardware, OS, runtime, compiler, dependency and configuration versions.
- Warm-up and steady-state policy.
- Repetitions, sample count, variance and confidence limitations.
- p50/p95/p99 and error rate where tail behavior matters.
- Isolation from unrelated load and known sources of measurement bias.

## Diagnosis
Use the right instrument: CPU profile, allocation/heap profile, distributed trace, query plan, network capture, system resource analysis or load test. The USE method (utilization, saturation, errors) is one useful resource-level lens, not a complete diagnosis method.

## Optimization loop
Baseline → profile → hypothesis → focused change → correctness tests → equivalent benchmark → regression analysis. Keep the change only when benefit is repeatable and worth the complexity.

## Anti-patterns
- Optimizing LOC rather than measured work.
- Benchmarking a path users do not execute.
- Reporting a single noisy run.
- Ignoring coordinated omission, warm-cache bias or tail latency.
- Moving the bottleneck or increasing memory/cost/security risk.
