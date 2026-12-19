# Failures are normal

## Principle
Design for partial failure, timeouts, retries, overload, cancellation and recovery.

## Counterexample / limitation
Unbounded retries can turn a local failure into a system-wide outage.

## Practical check
Test failure paths and bound retries, queues and resource consumption.

## Related workflow
Apply the relevant skill, record material assumptions and verify the outcome. This principle is guidance, not an excuse to override explicit requirements, safety constraints or applicable standards.
