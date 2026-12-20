# Telemetry design

Signal selection, instrumentation, alerting and dashboards for services and pipelines.

Freshness: verify semantic convention attribute names and stability levels against the current OpenTelemetry specification; last reviewed 2026-12.

## 1. Choosing signals by question
| Signal | Shape | Answers | Cost driver | Weakness |
|---|---|---|---|---|
| Metrics | Numeric time series, pre-aggregated | Is it healthy? How much, how fast, trend? Alerting | Number of unique label combinations (cardinality) | No per-request detail |
| Logs | Timestamped events, structured fields | What exactly happened in this component? | Volume (bytes/day) and retention | Hard to correlate across services without IDs |
| Traces | Causally linked spans across services | Where did time go / where did it fail for this request? | Span volume; sampling rate | Sampled; incomplete if propagation breaks |
| Profiles | Stack samples over time | Which code consumes CPU/memory? | Sampling frequency | Needs symbols and runtime support |
| Events (deploys, flags, config) | Discrete annotations | What changed right before the problem? | Low | Often missing entirely |
Rule: alert on metrics, investigate with traces and logs, explain resource use with profiles, correlate everything with change events.

## 2. Methods for choosing metrics
- **RED** (request-driven services): Rate of requests, Errors (count or ratio), Duration (latency distribution). One set per endpoint or operation class.
- **USE** (resources: CPU, memory, disks, NICs, pools, queues): Utilization (busy share), Saturation (queued/waiting work), Errors.
- **Golden signals**: latency, traffic, errors, saturation, a superset that combines both views.
- **Pipelines and batch**: freshness (age of newest processed data), throughput, correctness (records rejected), end-to-end completion time against deadline.
Measure latency as histograms, not averages; separate latency of successful and failed requests (fast failures distort percentiles).

## 3. Cardinality control
Series count for one metric = product of distinct values of its labels. Example: 20 routes x 5 status classes x 3 methods x 50 pods = 15,000 series; adding `user_id` with 1M values makes it unbounded.
- Allowed label values must be bounded and known: route templates (`/orders/{id}`), status class, method, region, version.
- Never: user IDs, request IDs, email, full URLs with query strings, raw error messages, timestamps.
- Put high-cardinality identifiers in traces and logs, where they are indexed per event, not in metrics.
- Use histograms with a fixed bucket layout or exponential histograms; avoid per-pod quantile summaries that cannot be aggregated.
- Review the top series producers regularly; set per-team limits in the metrics backend.

## 4. Structured logging
```json
{"timestamp":"2026-12-20T07:04:05.123Z","severity":"ERROR","service.name":"orders","service.version":"1.42.0",
 "trace_id":"4bf92f3577b34da6a3ce929d0e0e4736","span_id":"00f067aa0ba902b7",
 "event":"payment_authorization_failed","http.route":"/orders/{id}/pay","error.type":"TimeoutError",
 "duration_ms":3012,"order_id":"ord_8812"}
```
- One JSON object per line to stdout; stable event names; machine-parseable fields instead of interpolated sentences.
- Include trace and span IDs so logs join with traces.
- Severity used consistently: ERROR means someone may need to act; do not log expected client errors at ERROR.
- Redact or never log secrets, tokens, passwords, full card numbers and unnecessary personal data; test redaction.
- Sample or rate-limit noisy debug logs; keep error logs unsampled where affordable.

## 5. Trace context propagation
- Standard trace context header: `traceparent: 00-<32 hex trace-id>-<16 hex parent span-id>-<2 hex flags>`; flag `01` means sampled. `tracestate` carries vendor data. `baggage` carries application key-values (do not put secrets or personal data in baggage; it travels to every downstream service, possibly third parties).
- Propagate across every hop: HTTP and gRPC clients/servers, message queues (inject into message headers/attributes at publish, extract at consume, link consumer spans to producer context), scheduled jobs (new trace with links where relevant), and thread/async boundaries inside a process.
- Strip or reset incoming trace context at trust boundaries if external callers could abuse sampling decisions.
- Verify with an end-to-end request: one trace ID visible in every service's spans and logs.

## 6. OpenTelemetry instrumentation concepts
- **API vs SDK**: libraries depend on the API only; applications configure the SDK (providers, processors, exporters, samplers).
- **Resource**: attributes describing the producer, at minimum `service.name`, plus `service.version`, `deployment.environment.name` and host/container/k8s attributes from resource detectors.
- **Instrumentation**: automatic instrumentation for frameworks and clients first; manual spans for business operations and important internal steps; span names low-cardinality (`GET /orders/{id}`, not the raw URL).
- **Semantic conventions**: standard attribute names such as `http.request.method`, `http.response.status_code`, `http.route`, `server.address`, `db.system.name`, `messaging.system`, `error.type`; standard metric names and units (seconds for durations). Check stability level before depending on an attribute.
- **Span status and events**: set error status on failure with `error.type`; record exceptions as span events.
- **Collector**: receives OTLP, processes (batching, memory limiting, attribute redaction, tail sampling, resource enrichment) and exports to backends; deploy as agent (per node) and/or gateway (central).
- **Sampling**: head sampling (decision at trace start, cheap, may drop rare errors) vs tail sampling (decision after trace completes in a collector, can keep all errors and slow traces, needs all spans of a trace routed to the same collector instance and buffering memory). Parent-based sampling keeps decisions consistent across services.

## 7. Alert design on symptoms
- Page only on user-visible symptoms tied to SLOs (availability, latency, freshness); route cause-level signals (CPU high, pod restarts) to dashboards or tickets unless they predict imminent user impact.
- Every page has: owner, severity, runbook link, dashboard link, and a clear action.
- Multiwindow, multi-burn-rate alerting for an SLO with error budget over 30 days:

| Severity | Long window | Short window | Burn rate | Budget consumed when it fires |
|---|---|---|---|---|
| Page | 1 h | 5 min | 14.4 | 2% |
| Page | 6 h | 30 min | 6 | 5% |
| Ticket | 3 days | 6 h | 1 | 10% |
Both windows must exceed the threshold; the short window lets the alert reset quickly after recovery.

PromQL sketch for a 99.9% availability SLO (error budget 0.001):
```promql
(
  sum(rate(http_requests_total{job="orders",code=~"5.."}[1h]))
  / sum(rate(http_requests_total{job="orders"}[1h]))
) > (14.4 * 0.001)
and
(
  sum(rate(http_requests_total{job="orders",code=~"5.."}[5m]))
  / sum(rate(http_requests_total{job="orders"}[5m]))
) > (14.4 * 0.001)
```
Metric and label names depend on the instrumentation; adapt them. Low-traffic services need request-count minimums or synthetic traffic, otherwise single failures trigger pages.
- Suppress dependent alerts when an upstream dependency alert fires; aggregate per service, not per instance.
- Review alerts monthly: pages without action, alerts that never fire, and incidents not caught by any alert.

## 8. Dashboards
- Top level per service: SLO status and remaining budget, RED by key operation, saturation of the limiting resource, deploy and flag change markers.
- Drill-down: per dependency latency/errors, per instance/zone breakdowns, queue depth and consumer lag.
- Consistent layout across services so on-call engineers navigate unfamiliar services quickly.
- Each dashboard has an owner and purpose; delete unused ones.
- Use percentiles and heatmaps for latency; avoid averages as the only latency view.

## 9. Telemetry pipeline operations
- Monitor the pipeline itself: dropped spans/logs, exporter errors, queue sizes, collector memory.
- Budget telemetry cost per service (series count, log GB/day, span volume) and review growth with releases.
- Retention by purpose: high-resolution metrics short, downsampled long; logs by legal and debugging needs; traces short unless retained by tail sampling.

## 10. Verification checklist
- [ ] Each critical user journey has an SLI and an SLO with burn-rate alerts.
- [ ] One request shows a single trace across all services, queues included, with matching log trace IDs.
- [ ] No unbounded metric labels; series count per service within budget.
- [ ] Logs structured, redaction tested with seeded secrets.
- [ ] Synthetic failure (injected error rate) triggers the correct page within the expected detection time and resets after recovery.
- [ ] Every page links a runbook and dashboard; alert review cadence set.
