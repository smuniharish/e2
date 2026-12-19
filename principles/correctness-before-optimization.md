# Correctness before optimization

## Principle
An implementation must satisfy its required behavior and invariants before performance improvements are accepted.

## Counterexample / limitation
A faster result that changes rounding, ordering, authorization or failure semantics is not an optimization unless the changed behavior is explicitly intended.

## Practical check
Define invariants and acceptance tests; compare behavior before and after changes.

## Related workflow
Apply the relevant skill, record material assumptions and verify the outcome. This principle is guidance, not an excuse to override explicit requirements, safety constraints or applicable standards.
