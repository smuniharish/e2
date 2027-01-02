# Skill selection guide

Start every substantive task with `professional-foundations`; for engineering-heavy work, also load `engineering-foundations`. Then load only the domain and specialist skills that materially affect the task, the matching playbook and `workflows/<id>.json` for end-to-end process work, sector or jurisdiction overlays only when they apply, and linked references only when their detail is needed. `skills/routing.json` records the layers and the parent of every specialist skill.

| Task signal | Skills to consider |
|---|---|
| Ambiguous request or unclear root cause | `problem-solving`, `requirements-engineering` |
| Architecture or technology selection | `architecture-engineering`, `engineering-decisions`, `simplicity-engineering` |
| New module or API | `software-design`, `clean-code`, `api-engineering`, `testing-engineering` |
| Slow or resource-heavy system | `performance-engineering`, `algorithm-engineering`, `observability-engineering`, `database-engineering` |
| Security-sensitive feature | `security-engineering`, `privacy-engineering`, `code-review` |
| Production incident or resilience issue | `debugging`, `reliability-engineering`, `observability-engineering` |
| Distributed queue, replication or consistency | `distributed-systems`, `database-engineering`, `reliability-engineering` |
| Dependency or package changes | `dependency-engineering`, `release-engineering`, `security-engineering` |
| Keeping dependencies, runtimes or CI actions current | `latest-compatible-dependencies`, `dependency-engineering`, `testing-engineering` |
| Onboarding to or mapping an unfamiliar codebase | `codebase-knowledge-acquisition`, `knowledge-management`, `architecture-engineering` |
| READMEs, docs, release notes or user-facing text | `humanized-writing`, `knowledge-management`, `accessibility-engineering` |
| Data pipeline or predictive model | `data-engineering`, `ml-engineering`, `privacy-engineering` |
| LLM application or tool-using agent | `llm-engineering`, `agent-engineering`, `security-engineering` (also consult `evidence/ai-agent-safety.md`) |
| Complex task with independent workstreams or specialist review | `multi-agent-coordination`, `agent-engineering`, plus the relevant domain skills |
| Hardware, timing or physical interface | `embedded-systems`, `safety-critical-engineering`, `formal-methods` |
| Scientific simulation or numerical software | `scientific-computing`, `algorithm-engineering`, `formal-methods` |
| Accessibility-sensitive interface | `accessibility-engineering`, `requirements-engineering`, `testing-engineering` |
| Release or deployment | `devops-delivery`, `release-engineering`, `reliability-engineering` |
| Cleanup or refactoring | `dead-code-and-lifecycle`, `refactoring`, `testing-engineering`, `code-review` |
| Personal data, regulated sector or "does GDPR/DPDP/HIPAA apply?" | `privacy-engineering`, `governance-risk-compliance`, then the matching pack in `compliance/` |
| Python web service or framework choice (Flask, Django, FastAPI and others) | `python-engineering` (web-framework and Flask references), `api-engineering`, `security-engineering` |
| Unfamiliar or less common programming language | `engineering-foundations` plus the language profile in `languages/registry.json`; a specialist skill only if the registry lists one |

| Multidisciplinary product or complex lifecycle | `systems-engineering`, `quality-engineering`, `requirements-engineering` |
| Physical electronics or device | `hardware-engineering`, `embedded-systems`, `electrical-engineering` |
| Robot or cyber-physical control | `robotics-control-engineering`, `safety-critical-engineering`, `human-factors-engineering` |
| Mechanical design or simulation | `mechanical-engineering`, `scientific-computing`, `quality-engineering` |
| Network topology or protocol | `networking-engineering`, `security-engineering`, `reliability-engineering` |
| Cryptographic protocol or key management | `cryptography-engineering`, `security-engineering`, `privacy-engineering` |
| Manufacturing or production readiness | `manufacturing-engineering`, `quality-engineering`, `systems-engineering` |
| Human-operated or safety-sensitive interface | `human-factors-engineering`, `accessibility-engineering`, `safety-critical-engineering` |


## Business, product and organizational work

| Task signal | Skills to consider |
|---|---|
| Any substantive cross-domain task | `professional-foundations` plus the relevant specialists |
| Corporate/business strategy or operating model | `business-strategy`, `business-model-design`, `market-research`, `financial-planning-analysis`, `governance-risk-compliance` |
| Market sizing, customer research or competitor analysis | `market-research`, `data-analytics`, `business-strategy`, `product-discovery` |
| Product strategy, roadmap or lifecycle | `product-management`, `product-discovery`, `product-marketing`, `customer-experience`, `project-program-management` |
| Marketing plan, brand or positioning | `marketing-strategy`, `brand-management`, `market-research`, `product-marketing` |
| SEO, paid media, content or campaigns | `digital-marketing`, `search-engine-optimization`, `content-marketing`, `marketing-operations`, `demand-generation` |
| Product launch or market entry | `go-to-market-strategy`, `product-management`, `product-marketing`, `marketing-strategy`, `sales-engineering`, `customer-success` |
| B2B prospecting and qualification | `demand-generation`, `sales-development`, `sales-operations`, `market-research` |
| Sales discovery, technical demo or proposal | `sales-engineering`, `product-management`, `architecture-engineering`, `security-engineering`, `legal-contract-management` |
| Sales negotiation, pricing or discounting | `sales-negotiation`, `pricing-revenue-management`, `sales-operations`, `legal-contract-management`, `financial-planning-analysis` |
| Revenue process, CRM or forecast | `revenue-operations`, `sales-operations`, `marketing-operations`, `financial-planning-analysis`, `data-analytics` |
| Customer onboarding, retention or expansion | `customer-success`, `account-management`, `customer-experience`, `customer-support`, `product-management` |
| Customer support or service delivery | `customer-support`, `service-management`, `knowledge-management`, `business-operations`, `reliability-engineering` |
| Accounting, close or financial controls | `finance-accounting`, `internal-audit`, `governance-risk-compliance`, `tax-compliance` |
| Budget, forecast, runway or business case | `financial-planning-analysis`, `finance-accounting`, `business-strategy`, `treasury-cash-management` |
| Tax preparation or compliance | `tax-compliance`, `finance-accounting`, `legal-contract-management`; require local qualified review |
| Cash, banking, liquidity or FX | `treasury-cash-management`, `financial-planning-analysis`, `governance-risk-compliance` |
| Hiring or workforce capacity | `talent-acquisition`, `workforce-planning`, `people-operations`, `financial-planning-analysis` |
| Employee relations or workplace investigations | `employee-relations`, `people-operations`, `legal-contract-management`, `governance-risk-compliance` |
| Payroll and benefits | `payroll-benefits-operations`, `people-operations`, `finance-accounting`, `tax-compliance` |
| Training, skills or organizational capability | `learning-development`, `workforce-planning`, `knowledge-management`, `people-operations` |
| Procurement or supplier selection | `procurement`, `supply-chain-management`, `legal-contract-management`, `governance-risk-compliance` |
| Supply chain, inventory or logistics | `supply-chain-management`, `procurement`, `business-continuity`, `data-analytics`, `quality-process-improvement` |
| Projects, portfolios or transformation | `project-program-management`, `business-strategy`, `business-operations`, `organizational-change-management` |
| Process design and continuous improvement | `business-operations`, `business-analysis`, `quality-process-improvement`, `data-analytics` |
| Risk, compliance, audit or board governance | `governance-risk-compliance`, `internal-audit`, `board-governance`, `legal-contract-management`, `business-continuity` |
| Contracts or commercial obligations | `legal-contract-management`, `procurement`, `sales-negotiation`, `governance-risk-compliance` |
| Business continuity or crisis response | `business-continuity`, `service-management`, `reliability-engineering`, `supply-chain-management`, `corporate-communications` |
| Partnerships, alliances or channels | `partnerships-alliances`, `business-development`, `legal-contract-management`, `sales-operations` |
| Investor, shareholder or market communication | `investor-relations`, `corporate-communications`, `finance-accounting`, `governance-risk-compliance` |
| M&A, strategic investment or divestiture | `corporate-development`, `business-strategy`, `financial-planning-analysis`, `legal-contract-management`, `people-operations` |
| New venture evaluation, startup financing, investor or lender materials | `entrepreneurship-fundraising`, `financial-planning-analysis`, `investor-relations`, `business-model-design` |
| Innovation portfolio, experimentation stage gates or scaling new offerings | `innovation-management`, `product-discovery`, `business-strategy` |
| Energy, carbon or resource footprint of software, infrastructure or hardware | `sustainability-engineering`, `cloud-cost-optimization`, `performance-engineering` |
| Sustainability, ESG or responsible supply chain | `sustainability-esg`, `supply-chain-management`, `data-analytics`, `governance-risk-compliance` |
| Knowledge bases or agent retrieval | `knowledge-management`, `data-engineering`, `agent-engineering`, `privacy-engineering` |
| Facilities, physical assets or maintenance | `facilities-asset-management`, `procurement`, `business-continuity`, `safety-critical-engineering` |
| Accounts payable, invoices or supplier payments | `accounts-payable`, `procurement`, `vendor-management`, `finance-accounting`, `internal-audit` |
| Accounts receivable, collections or cash application | `accounts-receivable`, `billing-invoicing`, `finance-accounting`, `treasury-cash-management` |
| General ledger, journal controls or period close | `general-ledger-period-close`, `finance-accounting`, `internal-audit`, `tax-compliance` |
| Customer billing, usage or credit notes | `billing-invoicing`, `accounts-receivable`, `pricing-revenue-management`, `finance-accounting` |
| Employee expenses or corporate cards | `expense-management`, `finance-accounting`, `people-operations`, `internal-audit` |
| Supplier performance, renewals or exit | `vendor-management`, `procurement`, `supply-chain-management`, `governance-risk-compliance` |
| Stock, cycle counts or inventory valuation | `inventory-management`, `supply-chain-management`, `warehouse-operations`, `finance-accounting` |
| Warehouse, receiving, picking or dispatch | `warehouse-operations`, `inventory-management`, `logistics-management`, `safety-critical-engineering` |
| Freight, carriers or customs coordination | `logistics-management`, `supply-chain-management`, `vendor-management`, `governance-risk-compliance` |
| Production plan, MRP or work orders | `production-planning`, `manufacturing-engineering`, `inventory-management`, `quality-process-improvement` |
| Ticket statuses, routing or reopen logic | `ticket-lifecycle`, `customer-support`, `service-management`, `knowledge-management` |
| Major customer escalation | `support-escalation-management`, `ticket-lifecycle`, `business-continuity`, `security-engineering` |
| SLA/SLO targets and breach management | `service-level-management`, `service-management`, `business-continuity`, `reliability-engineering` |
| New customer implementation/onboarding | `customer-onboarding`, `customer-success`, `project-program-management`, `privacy-engineering` |
| Employee joiner/mover/leaver workflow | `employee-onboarding-offboarding`, `people-operations`, `security-engineering`, `payroll-benefits-operations` |
| Leave, attendance or overtime | `leave-and-attendance-management`, `payroll-benefits-operations`, `people-operations` |
| Employee goals, feedback or performance review | `performance-management`, `people-operations`, `learning-development`, `employee-relations` |
| Sales commissions or incentive payouts | `sales-commission-operations`, `sales-operations`, `finance-accounting`, `people-operations` |
| Product configuration, quoting or CPQ | `quoting-and-cpq`, `sales-engineering`, `pricing-revenue-management`, `sales-negotiation` |
| Territory, account assignment or quota coverage | `territory-and-account-planning`, `sales-operations`, `workforce-planning`, `account-management` |
| Initiative or project portfolio prioritization | `portfolio-management`, `project-program-management`, `business-strategy`, `financial-planning-analysis` |
| Staffing, workload or capacity constraints | `resource-capacity-management`, `workforce-planning`, `project-program-management`, `business-operations` |
| Timesheets, billable hours or project expenses | `time-and-expense-management`, `project-billing`, `payroll-benefits-operations`, `finance-accounting` |
| Milestone or time-and-materials billing | `project-billing`, `time-and-expense-management`, `accounts-receivable`, `legal-contract-management` |
| Subcontractor selection and oversight | `subcontractor-management`, `procurement`, `vendor-management`, `safety-critical-engineering` |
| Controlled documents, retention or legal holds | `document-record-management`, `knowledge-management`, `legal-contract-management`, `privacy-engineering` |
| Regulated or industry-specific work | `professional-foundations` plus applicable sector skills, current official standards/regulations and qualified domain reviewers |

## Specialist capabilities

Use these rows when a task needs specialist depth. Load the domain router first when one exists (`security-engineering`, `cloud-platform-engineering`, `data-engineering`, `database-engineering`, `ml-engineering`, `scientific-computing`), then only the specialists the task actually touches. For work spanning several specialists, `multi-agent-coordination` describes how to split ownership and integrate results.

### Application security

| Task signal | Skills to consider |
|---|---|
| Designing a feature, service or integration that adds trust boundaries, external inputs or sensitive data | `threat-modeling`, `security-engineering`, `architecture-engineering` |
| Building attack trees, abuse cases or a threat register; updating a threat model after design change | `threat-modeling`, `security-testing` |
| Security review of a pull request, diff or module; source-to-sink tracing; triaging static-analysis findings | `secure-code-review`, `code-review` |
| Fixing or preventing injection, XSS, CSRF, SSRF, XXE, unsafe deserialization, file upload, path traversal or open redirect | `web-application-security`, `secure-code-review` |
| Setting CSP, security headers, cookie flags or CORS policy | `web-application-security`, `frontend-engineering` |
| API authorization (object, function or property level), mass assignment, rate limits, JWT validation, GraphQL limits or webhook verification | `api-security`, `api-engineering` |
| Login, password storage, MFA, passkeys, sessions, account recovery, OAuth 2.0 or OIDC integration | `identity-access-management`, `cryptography-engineering` |
| Choosing or implementing RBAC, ABAC or relationship-based authorization and policy enforcement points; service identities | `identity-access-management`, `api-security` |
| Security test planning, authorization test matrices, fuzzing, DAST/SAST/SCA selection, scanner output triage or pentest scoping | `security-testing`, `testing-engineering` |
| Choosing a security verification level, defining security requirements or routing an unclear security request | `security-engineering`, `threat-modeling` |
| Selecting algorithms, AEAD, key management, TLS configuration or secure randomness | `cryptography-engineering`, `security-engineering` |

### Security operations, supply chain and AI security

| Task signal | Skills to consider |
|---|---|
| Storing, injecting, rotating or revoking credentials, API keys, certificates or tokens; secret leaked in code or logs | `secrets-management`, `security-incident-response` |
| CI secrets, workload identity federation, removing static cloud keys from pipelines | `secrets-management`, `software-supply-chain-security` |
| Build provenance, artifact signing, SBOMs, pinned CI actions, untrusted pull request workflows, registry or typosquat risk | `software-supply-chain-security`, `dependency-engineering` |
| Hardening container images, Pod Security Standards, securityContext, Kubernetes RBAC, NetworkPolicy, admission control | `container-kubernetes-security`, `kubernetes-engineering` |
| Cloud IAM least privilege, organisation guardrails, public exposure, cloud logging and detection, IaC policy scanning | `cloud-security`, `infrastructure-as-code` |
| Scanner findings backlog, CVE triage and prioritisation, remediation SLAs, risk acceptance, researcher disclosure reports | `vulnerability-management`, `dependency-engineering` |
| Suspected compromise, data exposure, malware, evidence preservation, breach communication and notification escalation | `security-incident-response`, `incident-management` |
| Prompt injection, agent tool permissions, LLM output handling, RAG access control, model or dataset supply chain, AI red-teaming | `llm-agent-security`, `agent-engineering` |
| Personal data inventory, minimisation, pseudonymisation or anonymisation, retention and deletion, privacy impact assessment | `privacy-engineering` |
| Lockfiles, dependency update policy, vulnerable or abandoned packages, licence compliance | `dependency-engineering`, `latest-compatible-dependencies` |

### Software engineering methods

| Task signal | Skills to consider |
|---|---|
| Turn a feature idea into a written spec with acceptance criteria and an implementation plan before coding | `specification-driven-development`, `requirements-engineering` |
| Execute a multi-step implementation plan with checkpoints and keep spec, tests and code in sync | `specification-driven-development`, `testing-engineering` |
| Model a complex business domain, define bounded contexts, aggregates, invariants or domain events | `domain-driven-design`, `software-design` |
| Integrate with a legacy or external model through an anti-corruption layer or context map | `domain-driven-design`, `architecture-engineering` |
| Identify, quantify, prioritise or communicate technical debt; build a debt register or paydown plan | `technical-debt-management`, `refactoring` |
| Find the root cause of an incident, defect escape or recurring problem; fishbone, fault tree, 5 whys, corrective actions | `root-cause-analysis`, `incident-management` |
| Write a blameless postmortem with verified causal hypotheses and preventive actions with owners | `root-cause-analysis`, `quality-process-improvement` |
| Review a pull request or respond to review feedback | `code-review`, `secure-code-review` |
| Reproduce, bisect and fix a bug or intermittent failure at its root cause | `debugging`, `root-cause-analysis` |
| Design a test strategy, fix flaky tests, add property-based, fuzz, contract or mutation tests | `testing-engineering` |
| Restructure code safely, get legacy code under test, strangler fig or expand-contract migration | `refactoring`, `testing-engineering` |

### Systems, concurrency and production operations

| Task signal | Skills to consider |
|---|---|
| Threads, async tasks, locks, atomics, deadlocks, data races, flaky concurrent tests, thread pool or queue sizing | `concurrency-engineering`, `testing-engineering` |
| Memory growth, OOM kills, leaks, too many open files, connection pool exhaustion, cache bounds, heap profiling, GC tuning | `memory-resource-management`, `performance-engineering` |
| Container memory and CPU requests and limits, runtime heap settings inside containers | `memory-resource-management`, `kubernetes-engineering` |
| Active outage or degradation, declaring incidents, incident roles, status updates, escalation | `incident-management`, `debugging` |
| Writing or reviewing a postmortem, tracking incident action items, on-call load and health | `incident-management`, `root-cause-analysis` |
| Launch or GA readiness review, rollout plan, go/no-go decision, handing a service to on-call | `production-readiness`, `reliability-engineering`, `release-engineering` |
| Contract-first API design, error model, pagination, idempotency keys, ETags, rate limits, webhooks, API versioning | `api-engineering`, `api-security` |
| Retries, timeouts, delivery semantics, outbox, sagas, consensus, leader election, fencing, partitioning | `distributed-systems`, `concurrency-engineering` |

### Cloud providers, storage, recovery and cost

| Task signal | Skills to consider |
|---|---|
| AWS accounts, Organizations, SCPs, IAM roles and policies, VPC design, EC2/ECS/EKS/Lambda choice, S3/RDS/DynamoDB on AWS | `aws-engineering`, `cloud-platform-engineering`, `identity-access-management` |
| Azure management groups, subscriptions, Entra ID, managed identities, Azure Policy, VNets, private endpoints, AKS/App Service/Container Apps choice | `azure-engineering`, `cloud-platform-engineering`, `identity-access-management` |
| Cloud bill growth, unit economics, tagging and cost allocation, rightsizing, commitment discounts, egress costs, FinOps, budgets and anomaly alerts | `cloud-cost-optimization`, `capacity-planning`, `financial-planning-analysis` |
| Block vs file vs object storage, IOPS/throughput sizing, filesystems, snapshots, lifecycle tiering, retention and immutability (WORM), erasure coding | `storage-engineering`, `database-engineering`, `disaster-recovery-engineering` |
| RPO/RTO, DR strategy (backup-restore, pilot light, warm standby, active-active), backup design, restore tests, failover and failback runbooks | `disaster-recovery-engineering`, `business-continuity`, `reliability-engineering` |
| Demand forecasting, load testing to saturation, headroom and N+1/N+2, Little's Law, quotas, autoscaling policy, capacity lead times | `capacity-planning`, `performance-engineering`, `cloud-cost-optimization` |
| Landing zone, multi-account or multi-subscription tenancy, region and zone strategy, well-architected review across providers | `cloud-platform-engineering`, `aws-engineering`, `azure-engineering` |
| SLIs, SLOs, error budgets, burn-rate alerting, load shedding, graceful degradation, retry storms and overload | `reliability-engineering`, `service-level-management`, `observability-engineering` |

### Containers, Kubernetes, infrastructure as code and delivery

| Task signal | Skills to consider |
|---|---|
| Kubernetes manifests, probes, requests/limits, PDB, HPA, scheduling, CrashLoopBackOff or Pending pods | `kubernetes-engineering`, `container-engineering`, `container-kubernetes-security` |
| Ingress, Gateway API, service mesh or in-cluster traffic splitting | `kubernetes-engineering`, `networking-engineering` |
| Dockerfile, image size, multi-stage builds, PID 1 and signal handling | `container-engineering`, `software-supply-chain-security` |
| Terraform or OpenTofu modules, remote state, drift, plan review, moved/import blocks | `infrastructure-as-code`, `cloud-platform-engineering`, `secrets-management` |
| Internal developer platform, golden paths, self-service templates, developer experience metrics | `platform-engineering`, `devops-delivery`, `product-management` |
| CI/CD pipeline, artefact promotion, canary or blue/green, feature flags, GitOps | `devops-delivery`, `release-engineering`, `kubernetes-engineering` |
| SLO burn-rate alerts, cardinality, structured logs, trace propagation, OpenTelemetry | `observability-engineering`, `service-level-management` |
| DNS records and TTLs, load balancing, TLS termination, CDN caching, connection draining | `networking-engineering`, `web-application-security` |

### Data engineering and databases

| Task signal | Skills to consider |
|---|---|
| Data checks, data contracts, schema compatibility, quarantine/dead-letter rows, volume or distribution anomalies, lineage and data incidents | `data-quality-engineering`, `data-engineering` |
| Streaming pipelines, event time and watermarks, windowing, stateful processing, exactly-once or idempotent sinks, Kafka-style consumer groups, CDC, replay | `stream-processing`, `data-engineering` |
| Normalisation, star or snowflake schemas, fact grain, conformed and slowly changing dimensions, data vault, lakehouse tables, raw/staged/mart layering | `data-modeling`, `data-engineering` |
| PostgreSQL schema, indexes, EXPLAIN ANALYZE, vacuum and bloat, locking, online migrations, pooling, partitioning, replication, PITR | `postgresql-engineering`, `database-engineering` |
| Choosing a data store, transactions and isolation anomalies, query plans, migrations, replication, sharding, caching or vector indexes | `database-engineering` |
| Batch ingestion, ETL vs ELT, orchestration DAGs, backfills, skew and shuffles, data governance and lineage | `data-engineering` |

### AI approach selection, classical ML and MLOps

| Task signal | Skills to consider |
|---|---|
| Deciding whether to use rules, classical ML, deep learning, search, an LLM, RAG, fine-tuning or an agent | `ai-solution-selection`, `ml-engineering` |
| AI feature cost and latency estimation or simplifying an over-engineered AI feature | `ai-solution-selection`, `llm-engineering` |
| Tabular prediction model, scikit-learn pipeline, cross-validation, leakage audit, calibration or threshold tuning | `classical-machine-learning`, `ml-engineering` |
| Suspiciously high offline model score or imbalanced classification metrics | `classical-machine-learning`, `data-quality-engineering` |
| Model experiment tracking, registry, promotion, shadow or canary rollout, rollback | `mlops`, `release-engineering` |
| Production model drift, retraining policy, delayed labels or model card | `mlops`, `observability-engineering` |
| End-to-end ML lifecycle or evaluation design spanning several stages | `ml-engineering`, `classical-machine-learning`, `mlops` |

### Deep learning, vision, language and serving

| Task signal | Skills to consider |
|---|---|
| Neural network training loop, PyTorch DataLoader, mixed precision, NaN loss, CUDA out of memory, DDP or FSDP, GPU profiling | `deep-learning-engineering`, `ml-engineering`, `performance-engineering` |
| Speech recognition, audio classification, or multimodal (image plus text) model training | `deep-learning-engineering`, `natural-language-processing`, `computer-vision` |
| Image classification, object detection, segmentation, keypoints or OCR model; labelling, augmentation, mAP, IoU or Dice | `computer-vision`, `deep-learning-engineering`, `data-quality-engineering` |
| Vision model fails on new cameras, sites or lighting; edge deployment of a vision model | `computer-vision`, `model-serving-inference` |
| Text classification, NER, entailment or zero-shot labelling; tokenisation, Hugging Face fine-tuning, macro-F1, BLEU or ROUGE | `natural-language-processing`, `deep-learning-engineering`, `classical-machine-learning` |
| Multilingual text model or benchmark contamination concerns | `natural-language-processing`, `llm-evaluation` |
| Deploying a model for batch, online, streaming or edge inference; p99 latency, dynamic batching, autoscaling, model rollout | `model-serving-inference`, `mlops`, `performance-engineering` |
| Model export to ONNX or torch.export, quantisation, pruning or distillation with accuracy checks | `model-serving-inference`, `deep-learning-engineering` |
| LLM serving capacity, KV cache memory, TTFT and inter-token latency, continuous batching, speculative decoding, cost per token | `model-serving-inference`, `llm-engineering`, `capacity-planning`, `cloud-cost-optimization` |

### Retrieval, RAG, LLM and agent engineering

| Task signal | Skills to consider |
|---|---|
| Search relevance, BM25, analyzers, embeddings, vector or ANN index tuning (HNSW, IVF, PQ), hybrid retrieval, reranking or retrieval metrics (recall@k, MRR, nDCG) | `information-retrieval`, `llm-evaluation`, `performance-engineering` |
| Retrieval-augmented generation: ingestion, chunking, grounded answers with citations, no-answer handling, re-indexing, retrieval-time permissions or injection in retrieved content | `rag-engineering`, `information-retrieval`, `llm-evaluation`, `llm-agent-security` |
| Evaluating LLM features: eval datasets, model-graded rubrics and judge calibration, pairwise comparisons, confidence intervals, CI regression suites, model or prompt swap decisions | `llm-evaluation`, `statistical-analysis`, `llm-engineering` |
| Prompt design, structured outputs and JSON schemas, tool or function calling contracts, context management, model selection or token cost estimation | `llm-engineering`, `llm-evaluation`, `llm-agent-security` |
| Agent architecture choice (workflow vs agent, orchestrator-workers, evaluator-optimizer), agent memory, tool permission tiers, approval gates and budgets | `agent-engineering`, `llm-agent-security`, `llm-evaluation` |
| Splitting work across subagents: decomposition, file ownership, task contracts, handoff reports and verifying delegated output | `multi-agent-coordination`, `agent-engineering` |

### Frontend, mobile, TypeScript and accessibility

| Task signal | Skills to consider |
|---|---|
| Web UI components, state placement, rendering mode (CSR/SSR/SSG/ISR/streaming), Core Web Vitals, frontend testing | `frontend-engineering`, `accessibility-engineering`, `typescript-engineering` |
| XSS-safe rendering, Content Security Policy, browser-side security review | `frontend-engineering`, `web-application-security` |
| iOS/Android/React Native/Flutter app, offline sync, mobile performance, store release | `mobile-engineering`, `accessibility-engineering`, `release-engineering` |
| Secure on-device storage, deep links, push notifications | `mobile-engineering`, `identity-access-management`, `secrets-management` |
| TypeScript type design, strict tsconfig, runtime validation at boundaries, async/promise bugs, ESM/CJS interop | `typescript-engineering`, `frontend-engineering`, `backend-engineering` |
| WCAG 2.2 AA audit, keyboard/focus, ARIA, contrast, screen reader testing | `accessibility-engineering`, `frontend-engineering`, `mobile-engineering` |

### Backend, Rust and Python

| Task signal | Skills to consider |
|---|---|
| Build or change an HTTP/RPC service, queue consumer, worker or scheduled job; idempotency, outbox, timeouts, pooling, graceful shutdown, health endpoints | `backend-engineering`, `api-engineering`, `observability-engineering` |
| Choose between a modular monolith and separate services; multi-tenant isolation in a shared database | `backend-engineering`, `distributed-systems`, `architecture-engineering` |
| Write, review or debug Rust code; borrow-checker, lifetime, Send/Sync or async errors; unsafe review; cargo, clippy, features, workspaces, MSRV | `rust-engineering`, `concurrency-engineering` |
| Write, review or debug Python code; pyproject packaging, lockfiles, typing with mypy or pyright, pytest | `python-engineering`, `testing-engineering` |
| Python concurrency (GIL, threads, multiprocessing, asyncio), profiling, pandas memory or performance problems | `python-engineering`, `performance-engineering` |
| Python security issues such as shell=True, pickle, yaml.load or unsafe archive extraction | `python-engineering`, `secure-code-review` |

### Language, cloud, database and streaming specialists

Load the parent domain skill as well; `skills/routing.json` records each specialist's parents.

| Task signal | Skills to consider |
|---|---|
| Writing, reviewing or upgrading Go code, go.mod or Go toolchains | `go-engineering`, `software-design` |
| Go service leaking goroutines, deadlocking or failing the race detector | `go-engineering`, `concurrency-engineering` |
| Go process OOM-killed or CPU-throttled in a container (GOMEMLIMIT, GOMAXPROCS) | `go-engineering`, `memory-resource-management`, `container-engineering` |
| Profiling Go CPU, heap, blocking or latency with pprof or trace | `go-engineering`, `performance-engineering` |
| Go dependency vulnerabilities, module proxies or reproducible Go builds | `go-engineering`, `dependency-engineering`, `software-supply-chain-security` |
| Writing or reviewing C or C++ code, classes, APIs or CMake builds | `c-cpp-engineering`, `software-design` |
| Segfault, heap corruption, use-after-free, leak or uninitialised read in native code | `c-cpp-engineering`, `memory-resource-management` |
| Hardening native builds, fixing buffer or integer overflows, CERT compliance | `c-cpp-engineering`, `secure-code-review` |
| Embedded or safety-related C/C++ (firmware, MISRA subsets, certification) | `c-cpp-engineering`, `embedded-systems`, `safety-critical-engineering` |
| Profiling or optimising C/C++ hot paths with perf, valgrind or benchmarks | `c-cpp-engineering`, `performance-engineering` |
| Data races, atomics or lock ordering in C/C++ | `c-cpp-engineering`, `concurrency-engineering` |
| Zig, Nim, Crystal or D code, or their C-ABI interop and build tooling | `c-cpp-engineering` (systems-languages reference), `software-design` |
| Java/Kotlin service design, review or debugging on the JVM | `java-engineering`, `software-design` |
| JVM GC pauses, heap sizing, OutOfMemoryError or container OOM kills | `java-engineering`, `memory-resource-management` |
| Virtual threads, java.util.concurrent, Kotlin coroutines or thread dumps | `java-engineering`, `concurrency-engineering` |
| Spring/Jakarta/Ktor backend services, startup and container deployment | `java-engineering`, `backend-engineering` |
| Maven/Gradle dependency conflicts, reproducible builds or Java dependency CVEs | `java-engineering`, `software-supply-chain-security` |
| C#/.NET application design, review or debugging | `dotnet-engineering`, `software-design` |
| ASP.NET Core latency, thread-pool starvation or async deadlocks | `dotnet-engineering`, `concurrency-engineering` |
| .NET GC configuration, memory growth, container OOM or dump analysis | `dotnet-engineering`, `memory-resource-management` |
| ASP.NET Core services, hosting, containers or Native AOT publishing | `dotnet-engineering`, `backend-engineering` |
| NuGet central package management, lock files or .NET dependency vulnerabilities | `dotnet-engineering`, `software-supply-chain-security` |
| Google Cloud project, folder or organization policy design, landing zone | `gcp-engineering`, `cloud-platform-engineering` |
| GCP IAM, service account keys, Workload Identity Federation, GitHub Actions to Google Cloud | `gcp-engineering`, `identity-access-management` |
| Shared VPC, firewall policies, Cloud NAT, Private Service Connect, Google Cloud load balancers | `gcp-engineering`, `networking-engineering` |
| GKE Autopilot or Standard, Cloud Run, Cloud Run functions deployment and scaling | `gcp-engineering`, `kubernetes-engineering` |
| Choosing Cloud SQL, AlloyDB, Spanner, Firestore or Bigtable; Pub/Sub ordering or exactly-once | `gcp-engineering`, `database-engineering` |
| Google Cloud billing export, budgets, committed use discounts | `gcp-engineering`, `cloud-cost-optimization` |
| Cassandra or DynamoDB table design, partition key, clustering or sort key, single-table design | `partitioned-nosql-engineering`, `database-engineering` |
| DynamoDB throttling, hot partitions, capacity mode, GSI or LSI choice | `partitioned-nosql-engineering`, `aws-engineering` |
| Cassandra tombstones, large partitions, compaction, repair, consistency levels or LWT | `partitioned-nosql-engineering`, `distributed-systems` |
| DynamoDB global tables conflicts, Cassandra multi-datacentre replication, PITR restore | `partitioned-nosql-engineering`, `disaster-recovery-engineering` |
| DynamoDB Streams or Cassandra CDC consumers, backfill or migration into a NoSQL store | `partitioned-nosql-engineering`, `stream-processing` |
| Designing Kafka topics, partition counts, keys or replication settings | `kafka-engineering`, `stream-processing` |
| Kafka consumer lag, rebalance storms, duplicates or missing records | `kafka-engineering`, `stream-processing`, `observability-engineering` |
| Kafka producer acks, idempotence or transactions (exactly-once within Kafka) | `kafka-engineering`, `distributed-systems` |
| Schema Registry compatibility or Avro/Protobuf schema evolution on Kafka topics | `kafka-engineering`, `data-modeling` |
| Kafka Connect or Debezium CDC connectors | `kafka-engineering`, `postgresql-engineering`, `data-engineering` |
| KRaft upgrades, ZooKeeper migration, Kafka ACLs or MirrorMaker 2 failover | `kafka-engineering`, `disaster-recovery-engineering` |
| Slow, failing or costly Spark jobs (skew, spill, shuffle, OOM) | `spark-engineering`, `performance-engineering` |
| Writing or reviewing PySpark, Scala Spark or Spark SQL pipelines | `spark-engineering`, `data-engineering` |
| Spark Structured Streaming checkpoints, watermarks, state or sinks | `spark-engineering`, `stream-processing` |
| Delta Lake, Iceberg or Hudi compaction, vacuum, snapshot expiry or time travel | `spark-engineering`, `data-modeling` |
| Reducing Spark cluster cost or right-sizing executors | `spark-engineering`, `cloud-cost-optimization` |
| Designing MongoDB documents (embed versus reference, array growth, 16 MiB limit) | `mongodb-engineering`, `data-modeling` |
| Slow MongoDB query, COLLSCAN, in-memory SORT or aggregation pipeline tuning | `mongodb-engineering`, `performance-engineering` |
| MongoDB transactions, write concern, read concern or read preference choices | `mongodb-engineering`, `distributed-systems` |
| Choosing or changing a MongoDB shard key, balancer issues or resharding | `mongodb-engineering`, `database-engineering`, `capacity-planning` |
| MongoDB change streams, backup, PITR or replica set failover | `mongodb-engineering`, `stream-processing`, `disaster-recovery-engineering` |
| Slow MySQL query, EXPLAIN or EXPLAIN ANALYZE review, index or histogram design | `mysql-engineering`, `performance-engineering` |
| MySQL lock wait timeouts, deadlocks or isolation level choice | `mysql-engineering`, `concurrency-engineering` |
| ALTER TABLE on a large MySQL table, metadata lock stalls, gh-ost or pt-online-schema-change | `mysql-engineering`, `database-engineering` |
| MySQL replication lag, GTID failover, semisynchronous or group replication / InnoDB Cluster | `mysql-engineering`, `distributed-systems`, `disaster-recovery-engineering` |
| MySQL backup, binlog point-in-time recovery or upgrade from 8.0 to 8.4 LTS | `mysql-engineering`, `disaster-recovery-engineering` |
| Designing Redis or Valkey keys, data structures, TTLs or caching implementation | `redis-engineering`, `database-engineering` |
| Redis memory pressure, evictions, OOM errors, big keys or fragmentation | `redis-engineering`, `capacity-planning` |
| Redis latency spikes, SLOWLOG or blocking commands | `redis-engineering`, `performance-engineering`, `observability-engineering` |
| Redis persistence, replication, Sentinel failover or Cluster resharding and CROSSSLOT errors | `redis-engineering`, `disaster-recovery-engineering`, `distributed-systems` |
| Distributed locks, rate limiters or work queues built on Redis (including streams) | `redis-engineering`, `distributed-systems`, `concurrency-engineering` |
| Redis ACLs, TLS or exposure review, or Redis versus Valkey licence questions | `redis-engineering`, `security-engineering` |
| Writing or reviewing Ruby or Rails code | `ruby-engineering`, `backend-engineering` |
| Rails mass assignment, CSRF or injection review | `ruby-engineering`, `web-application-security` |
| ActiveRecord N+1 queries or slow Rails endpoints | `ruby-engineering`, `database-engineering` |
| Puma memory growth, GVL contention or YJIT/ZJIT choice | `ruby-engineering`, `performance-engineering` |
| Ruby or Rails version upgrade | `ruby-engineering`, `dependency-engineering` |
| Writing or reviewing PHP, Laravel or Symfony code | `php-engineering`, `backend-engineering` |
| PHP type juggling, unserialize, include or SQL injection review | `php-engineering`, `web-application-security` |
| Eloquent or Doctrine N+1 queries | `php-engineering`, `database-engineering` |
| PHP-FPM, OPcache or JIT tuning | `php-engineering`, `performance-engineering` |
| PHP, Composer or framework upgrade | `php-engineering`, `dependency-engineering` |
| Writing or reviewing Scala code | `scala-engineering`, `java-engineering` |
| Scala 2 to Scala 3 migration or cross-building | `scala-engineering`, `dependency-engineering` |
| Cats Effect or ZIO starvation, blocking or Future misuse | `scala-engineering`, `backend-engineering` |
| Akka licence change or Pekko migration | `scala-engineering`, `software-supply-chain-security` |
| Spark jobs written in Scala | `spark-engineering`, `scala-engineering` |
| Swift code, Swift 6 migration, Sendable or actor isolation errors | `swift-engineering`, `concurrency-engineering` |
| iOS or macOS app code in Swift or Objective-C | `swift-engineering`, `mobile-engineering` |
| Objective-C to Swift migration or bridging headers | `swift-engineering`, `refactoring` |
| Retain cycles or memory growth in Swift apps | `swift-engineering`, `memory-resource-management` |
| Server-side Swift with Vapor or SwiftNIO | `swift-engineering`, `backend-engineering` |
| Dart or Flutter code, Dart 3 features, null safety | `dart-engineering`, `mobile-engineering` |
| Flutter jank, rebuild storms or DevTools profiling | `dart-engineering`, `performance-engineering` |
| Flutter web builds and bundle size | `dart-engineering`, `frontend-engineering` |
| pub dependencies, pubspec.lock or Dart SDK upgrades | `dart-engineering`, `dependency-engineering` |
| Elixir or Erlang code, OTP supervision trees, GenServer design | `elixir-erlang-engineering`, `backend-engineering` |
| BEAM clustering, Erlang distribution or netsplits | `elixir-erlang-engineering`, `distributed-systems` |
| Phoenix or Ecto applications | `elixir-erlang-engineering`, `postgresql-engineering` |
| BEAM memory, mailbox or scheduler problems | `elixir-erlang-engineering`, `performance-engineering` |
| Atom exhaustion, binary_to_term or Sobelow findings | `elixir-erlang-engineering`, `web-application-security` |
| Haskell code, GHC, cabal or Stack project | `haskell-engineering`, `software-design` |
| Haskell space leak, thunk build-up or heap profiling | `haskell-engineering`, `performance-engineering` |
| Haskell STM, async or asynchronous exceptions | `haskell-engineering`, `concurrency-engineering` |
| OCaml code, opam, dune or OCaml 5 domains and effects | `haskell-engineering`, `software-design` |
| QuickCheck, hedgehog or QCheck property tests | `haskell-engineering`, `testing-engineering` |
| Julia code, Project.toml or Pkg environment | `julia-engineering`, `scientific-computing` |
| Slow or allocating Julia code, @code_warntype or BenchmarkTools | `julia-engineering`, `performance-engineering` |
| Julia numerical accuracy, BigFloat or tolerances | `julia-engineering`, `numerical-methods` |
| Julia threads, Distributed or CUDA.jl | `julia-engineering`, `concurrency-engineering` |
| Julia time-to-first-X, precompilation or PackageCompiler | `julia-engineering`, `release-engineering` |
| SystemVerilog, Verilog or VHDL RTL design or review | `hardware-description-engineering`, `hardware-engineering` |
| Clock domain crossing, metastability or reset synchroniser | `hardware-description-engineering`, `hardware-engineering` |
| HDL testbench, UVM or cocotb | `hardware-description-engineering`, `testing-engineering` |
| SystemVerilog assertions or SymbiYosys formal | `hardware-description-engineering`, `formal-methods` |
| FPGA bitstream, register map for firmware or soft-core SoC | `hardware-description-engineering`, `embedded-systems` |
| Writing or reviewing a Bash or POSIX sh script, CI step or container entrypoint | `shell-scripting-engineering`, `devops-delivery` |
| Writing or reviewing PowerShell scripts or modules, PSScriptAnalyzer or Pester | `shell-scripting-engineering`, `platform-engineering` |
| Porting a script across GNU, BSD/macOS and BusyBox, or between Windows PowerShell 5.1 and PowerShell 7 | `shell-scripting-engineering`, `container-engineering` |
| Reviewing scripts for command injection, secrets in argv or curl-pipe-bash installers | `shell-scripting-engineering`, `secure-code-review`, `software-supply-chain-security` |
| Perl, Lua or Tcl scripts, or sandboxing embedded Lua or Tcl | `shell-scripting-engineering`, `security-engineering` |

### Statistics, research methods and numerical computing

| Task signal | Skills to consider |
|---|---|
| Hypothesis tests, confidence intervals, effect sizes, power, regression diagnostics or A/B test analysis | `statistical-analysis`, `data-analytics` |
| Causal effect estimation from observational or quasi-experimental data | `statistical-analysis`, `research-methodology` |
| Designing a study, experiment protocol, survey or benchmark comparison; validity threats; pre-registration | `research-methodology`, `statistical-analysis` |
| Comparing ML or AI systems against a baseline with controlled, reproducible experiments | `research-methodology`, `llm-evaluation`, `classical-machine-learning` |
| Floating-point error, ill-conditioned linear systems, root finding, quadrature, ODE stiffness or optimiser convergence | `numerical-methods`, `scientific-computing` |
| Verifying numerical code with manufactured solutions or convergence-order tests | `numerical-methods`, `scientific-computing` |

## Central engineering and compliance registries

Skills apply shared registries instead of redefining them:

- **Engineering rules.** [`principles/engineering-rules.json`](../principles/engineering-rules.json) holds the authoritative clean-code, design, correctness, performance, reliability, testing, documentation, security and minimum-sufficient-implementation rules. Apply a rule only when its `applies_when` holds, respect `not_applicable_when`, and record waivers in `principles/rule-exceptions.json`.
- **Minimum sufficient implementation policy.** [`principles/policies/minimum-sufficient-implementation.md`](../principles/policies/minimum-sufficient-implementation.md) applies to every implementation recommendation. Choose the simplest option that passes every mandatory requirement, and never trade correctness, security or safeguards for fewer lines.
- **Compliance.** Find candidate frameworks in [`compliance/frameworks.json`](../compliance/frameworks.json) and jurisdiction `compliance_frameworks`. Decide applicability from facts using each pack's scope questions. This is engineering guidance, not legal advice.
- **Languages.** [`languages/registry.json`](../languages/registry.json) identifies the language and its maturity. Parser support alone never implies specialist guidance.

## Selection rules

1. Start with the user's actual task and acceptance criteria, not the skill catalogue.
2. Load the smallest relevant set; do not load all skills by default.
3. Add cross-cutting skills when the task crosses their boundaries (for example, security and privacy for personal data).
4. If two skills recommend conflicting approaches, use `engineering-decisions` and identify hard constraints.
5. A skill is guidance, not authorization to run tools or change systems.
6. Explicitly assess multi-agent collaboration for substantial or multidisciplinary work. Recommend specialist roles when independent workstreams materially improve the outcome; do not spawn agents for simple or tightly coupled work.
7. If no skill fits, use the foundation workflow and propose a new skill only when the gap recurs or carries material risk.
