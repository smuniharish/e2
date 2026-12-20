# Specification Languages and Tools: Choosing the Right Formal Method

Formal methods range from lightweight (property-based tests derived from a specification) to heavyweight (machine-checked proofs). Choose by the property, the kind of system, the assurance needed and the effort available.

Freshness: tool capabilities and versions change; last reviewed 2026-12.

## 1. The spectrum

| Approach | What you write | What the tool does | Guarantee | Typical effort |
|---|---|---|---|---|
| Property-based testing | Executable properties over generated inputs or operation sequences | Random generation with shrinking to minimal failing cases | Evidence on sampled inputs only | Hours to days |
| Design by contract / runtime assertions | Pre- and postconditions, invariants in code | Checks at runtime (and in tests) | Violations caught when exercised | Low, incremental |
| Explicit-state model checking | A state-machine model of a design and temporal properties | Exhaustive search of reachable states within finite bounds | No violation within the bounds | Days to weeks for a protocol |
| Bounded relational model finding | Structures, relations, constraints, assertions | Searches all instances up to a scope with a SAT solver | No counterexample within the scope | Days |
| Symbolic or bounded model checking of code | Annotated source (C, Rust, Java, etc.) | Explores paths up to a bound with SAT/SMT | No violation of checked properties up to the bound | Days to weeks |
| Deductive verification (auto-active) | Code with specifications and loop invariants | SMT solver discharges verification conditions | Proof for all inputs, relative to the specification and tool soundness | Weeks; expertise needed |
| Interactive proof assistants | Definitions, theorems and proof scripts | Kernel checks every proof step | Highest confidence; relative to the specification and trusted kernel | Months to years |
| Abstract interpretation / sound static analysis | Mostly nothing extra; configuration | Over-approximates all executions to prove absence of error classes (overflow, null dereference, out-of-bounds) | Sound for the analysed class; may report false alarms | Days to weeks to triage |

Key point: every method verifies a **model or specification**. The guarantee is only as good as the match between that specification and the real requirement, and between the model and the implementation.

## 2. Choosing by problem

| Problem | First choice | Why |
|---|---|---|
| Distributed protocol, consensus, replication, cache coherence, workflow with retries | Temporal-logic state-machine specification with a model checker (for example TLA+ with its model checker, or a similar tool) | Concurrency bugs live in rare interleavings; exhaustive search finds them and gives traces |
| Data model, permissions, configuration rules, schema constraints | Relational model finder (for example Alloy) | Finds small counterexample structures to intended rules quickly |
| Mutable behaviour over time in a structural model | Relational modelling with mutable relations and temporal operators (recent Alloy versions support this) | Combines structure and dynamics in one model |
| Library or service API with a simple reference model | Stateful property-based testing against the model | Runs against real code; cheap; good regression net |
| Parsers, serialisers, codecs | Round-trip and differential properties; fuzzing | Many edge cases; oracles are easy to state |
| Safety-critical algorithm or kernel (control law, scheduler, crypto primitive) | Deductive verification or proof assistant; sound static analysis for runtime errors | Need guarantees for all inputs, often with certification credit |
| Absence of runtime errors in embedded C | Sound static analysis plus bounded model checking | Proves classes of errors absent at scale |
| Smart contract or financial calculation with high loss exposure | Model checking of the state machine plus property-based tests; proofs for core invariants | Irreversible failures justify the effort |

## 3. Temporal-logic state-machine specifications

Core ideas:
- State is a set of variables; behaviour is a sequence of states.
- An initial-state predicate and a next-state relation (a disjunction of actions, each relating current and primed next values).
- Properties: **invariants** (true in every reachable state: type correctness, mutual exclusion, no lost writes), and **temporal properties** (eventually something good happens; one state always leads to another).
- **Fairness** assumptions state which enabled actions must eventually be taken; liveness properties usually need them. Too much fairness hides real starvation; too little makes liveness fail trivially.
- **Refinement**: a lower-level spec implements a higher-level one under a mapping; used to check that a detailed protocol satisfies an abstract specification.

Practical tips:
- Start with the abstract specification of what the system must do (for example "a linearisable key-value store"), then the protocol.
- Bound the model explicitly: number of nodes, messages in flight, values, retries. Start tiny (2-3 nodes), increase until runs become slow.
- Model the environment's failure behaviour deliberately: message loss, duplication, reordering, crash and restart with or without durable state, clock skew if relevant.
- Use symmetry and state constraints to keep the state space tractable; check that constraints do not exclude the states where bugs live.
- Always check a mutated spec fails, so properties are not vacuous.
- Use simulation (random long traces) for models too large to exhaust, and say that coverage is partial.

## 4. Relational modelling

Core ideas:
- Signatures (sets of atoms) and relations (fields) describe structure; facts constrain all instances; predicates and functions name reusable constraints.
- Assertions are checked by searching for counterexamples within a scope (maximum number of atoms per signature). "No counterexample for scope 5" is bounded evidence, motivated by the small-scope hypothesis that most bugs have small counterexamples.
- Run predicates to see example instances; an unsatisfiable predicate means the constraints contradict each other - a common modelling error worth checking explicitly.
- Recent versions add mutable signatures and fields, next-state (primed) expressions and linear temporal logic, with traces bounded by a number of steps; unbounded checking needs a complete temporal model checker back end.

## 5. Property-based testing

Kinds of properties that work well:
- **Round trip:** decode(encode(x)) == x.
- **Invariants:** sorted output is a permutation of input and is ordered; balance never negative.
- **Model-based / differential:** the implementation agrees with a simple reference model, an older version or another implementation.
- **Metamorphic:** a known transformation of input produces a predictable transformation of output (search results for a narrower query are a subset).
- **Idempotence and commutativity** where the domain requires them.

Stateful testing generates sequences of operations (rules), maintains a model, checks invariants after each step, and shrinks failures to a minimal sequence. Persist failing examples in the test database or as explicit regression tests. Use deterministic seeds in CI where reproducibility matters, and raise example counts in nightly runs.

## 6. Proof assistants and deductive verification

Use when "all inputs, all executions" must be guaranteed and certification or loss exposure justifies the cost. Practical points:
- Specification review is the critical step; a proved program meeting a wrong specification is still wrong.
- Keep the trusted base small and listed: proof kernel, compiler or extraction, hardware model, axioms, solver.
- Budget for proof maintenance: changes to code require proof changes.
- Combine with testing; proofs say nothing about properties that were not specified (performance, usability, unspecified failure modes).

## 7. Reporting what was verified

A verification statement should include:
1. Requirement or property names and their formal text.
2. Model or code version and hash.
3. Assumptions: environment, failure model, fairness, atomicity, trusted components.
4. Bounds or scopes for bounded methods; number of states explored or time spent.
5. Tool name and version, options, and result (including counterexamples found and fixed).
6. Gaps: what is not modelled; the relationship between model and implementation (conformance tests, refinement, code generation).
7. Reviewer and date.

Never write "formally verified" without this context.
