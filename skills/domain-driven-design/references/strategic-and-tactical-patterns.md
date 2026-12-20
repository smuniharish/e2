# Strategic and tactical patterns

## 1. Context-map notation
A context map can be a diagram plus a table. Keep the table authoritative; diagrams drift.

| Upstream | Downstream | Pattern | Contract | Versioning | Owner contact |
|---|---|---|---|---|---|
| Catalogue | Ordering | Open host + published language | `catalogue.product.v2` JSON schema over HTTP | additive changes only; v3 needs 90-day overlap | Catalogue team |
| Legacy ERP | Billing | ACL in Billing | nightly CSV + SOAP lookup | ERP controls; Billing translator absorbs | ERP vendor |
| Ordering | Fulfilment | Customer / supplier, published events | `OrderSubmitted v1` (protobuf) | backward-compatible fields only | Ordering team |
| Identity | all | Conformist (generic subdomain) | OIDC tokens and claims | provider-defined | Platform team |

Text form for a quick sketch:
```text
[Catalogue] --OHS/PL--> [Ordering] --events--> [Fulfilment]
[Legacy ERP] --(ACL)--> [Billing]
[Identity] ==conformist==> *
```

Checks on a map:
- Every arrow has an upstream, a downstream, a pattern and a named contract.
- No two contexts share writable tables unless it is a deliberate, tiny shared kernel with joint tests.
- Contexts that call each other synchronously in both directions are a smell: consider merging or reversing one dependency through events.

## 2. Finding boundaries
Signals that a boundary belongs between two areas:
- The same term has different definitions or lifecycles ("Account" in sign-in vs in the general ledger).
- Different experts own the rules.
- Different rates of change or release cadences.
- Different consistency needs (real-time stock vs nightly reporting).
- Data flows one way and the downstream mostly needs a projection.

Signals that a boundary is wrong:
- Most features require coordinated changes in both contexts.
- High-volume synchronous calls in both directions.
- A context's model is a copy of another's with renamed fields.
- Distributed transactions are proposed to keep the two in step.

## 3. Domain event design
- Name in past tense in the ubiquitous language: `ShipmentDispatched`, not `UpdateShipmentStatus`.
- Include: event ID (unique, for idempotency), event type and schema version, aggregate ID, aggregate version or sequence, occurred-at timestamp (UTC), and the business facts consumers need.
- Distinguish **internal domain events** (within a context, may change freely) from **integration events** (cross-context, part of a published language, versioned and backward compatible).
- Prefer facts over commands across contexts: publish "what happened" and let downstream policies decide what to do.
- Avoid putting full aggregate state in every event unless consumers need it ("event-carried state transfer" trades payload size and data exposure for fewer callbacks).
- Ordering: guarantee order per aggregate (partition by aggregate ID) rather than globally. Consumers check aggregate version to ignore stale events.
- Idempotency: consumers record processed event IDs (or use natural upserts) so redelivery is harmless.

Example integration event:
```json
{
  "event_id": "8b1d7c1e-3a59-4f8e-9a51-0d4b2f7e6c10",
  "type": "ordering.OrderSubmitted",
  "schema_version": 1,
  "order_id": "ord_123",
  "order_version": 7,
  "occurred_at": "2026-05-10T09:14:03Z",
  "customer_id": "cus_42",
  "total": {"amount": "129.90", "currency": "EUR"},
  "lines": [{"sku": "SKU-1", "quantity": 2}]
}
```

## 4. Cross-aggregate and cross-context workflows
| Need | Pattern | Notes |
|---|---|---|
| React to one event with one action | Policy / event handler | "When OrderSubmitted, reserve stock" |
| Multi-step business process with compensation | Saga (choreographed or orchestrated) | Each step is a local transaction; define compensating action per step |
| Long-running process with timeouts and state | Process manager (orchestrator) | Persist process state; handle timeout events explicitly |
| Read data across contexts for display | Read model / projection | Built from events; eventually consistent; never write back through it |

Compensation example for order placement:
1. Ordering: `OrderSubmitted`.
2. Inventory: reserve stock -> `StockReserved` or `StockReservationFailed`.
3. Payments: authorise -> `PaymentAuthorised` or `PaymentDeclined`.
4. On `PaymentDeclined`: Inventory releases reservation (compensation), Ordering marks order `rejected`.
Specify timeouts (for example, reservation expires if payment is not authorised within 15 minutes) and test each failure branch.

## 5. Transaction boundary rules
- One aggregate instance modified per database transaction. Creating a new aggregate and modifying another in one transaction is a smell; use an event unless there is a strong reason.
- Optimistic concurrency via a version column; surface conflicts as a domain-meaningful error or retry when the command is safe to repeat.
- Events leave the process through an outbox written in the same transaction; a relay publishes at least once.
- Reads for decisions across aggregates are allowed (a domain service may read several) but the decision is written to one aggregate; accept that the read may be slightly stale and design the rule accordingly.

## 6. Enforcing boundaries in code
Package layout per context:
```text
src/
  ordering/
    domain/          # aggregates, value objects, domain events, repository interfaces
    application/     # use cases (application services), command DTOs
    infrastructure/  # repository implementations, outbox, ACLs, messaging
    api/             # HTTP handlers, published-language schemas
  billing/
    ...
```
Dependency rules:
- `domain` imports nothing from `application`, `infrastructure` or `api`.
- One context never imports another context's `domain`; integrate through `api` clients or events.

Enforce with an architecture test. For Python, import-linter contracts can express forbidden imports; for Java, ArchUnit; for .NET, NetArchTest or analyzers; for TypeScript, eslint-plugin-boundaries or dependency-cruiser rules. Verify rule syntax against the installed tool's documentation.

Minimal language-agnostic check (Python example scanning imports):
```python
import ast, pathlib

def test_ordering_domain_has_no_infrastructure_imports():
    for path in pathlib.Path("src/ordering/domain").rglob("*.py"):
        tree = ast.parse(path.read_text(encoding="utf-8"))
        for node in ast.walk(tree):
            names = []
            if isinstance(node, ast.Import):
                names = [a.name for a in node.names]
            elif isinstance(node, ast.ImportFrom) and node.module:
                names = [node.module]
            for name in names:
                assert not name.startswith(("ordering.infrastructure", "billing.")), f"{path}: {name}"
```

## 7. Testing aggregates in domain language
Given/when/then over commands and events keeps tests independent of storage:
```python
def test_submitting_empty_order_is_rejected():
    order = Order("ord_1", "EUR")
    with pytest.raises(ValueError, match="empty order"):
        order.submit()
    assert order.pending_events == []

def test_submit_emits_order_submitted_once():
    order = Order("ord_1", "EUR")
    order.add_line("SKU-1", 2, Money(Decimal("10.00"), "EUR"))
    order.submit()
    order.submit()
    assert order.pending_events == [OrderSubmitted("ord_1", Money(Decimal("20.00"), "EUR"))]
```
Concurrency test for the repository: load the same aggregate twice, save the first, assert saving the second raises a conflict.

## 8. Worked decomposition (condensed)
Domain: a clinic booking platform.

Glossary conflicts found: "appointment" (patient-facing booking slot vs clinician's schedule block), "patient" (marketing lead vs clinical record subject).

Subdomains:
- Core: Scheduling (slot allocation rules, overbooking policy, clinician constraints).
- Supporting: Patient intake, Reminders.
- Generic: Identity, Payments, Email/SMS delivery.

Contexts and relationships:
- Scheduling (core, tactical DDD): aggregates `ClinicianSchedule` (invariant: no overlapping blocks per clinician per day) and `Booking` (invariant: one active booking per slot hold; cancellation window rules). Bookings reference schedules by ID; slot holds are reserved on the `ClinicianSchedule` aggregate to keep the no-double-booking invariant inside one aggregate.
- Intake (supporting, simple CRUD with validation), consumes `BookingConfirmed` events.
- Reminders (supporting), consumes `BookingConfirmed` and `BookingCancelled`, conformist to Scheduling's published language.
- Payments (generic, external provider) behind an ACL in Scheduling translating provider statuses to `DepositPaid` / `DepositFailed`.

Consistency choices: double-booking prevention is immediate (single aggregate); reminder scheduling is eventual (seconds); deposit failure triggers a saga that releases the slot hold after a 10-minute timeout.

## 9. Repository update, application service, outbox and anti-corruption layer
The unit-of-work (`uow`), `BillingCustomer`, `CustomerId`, `EmailAddress` and `TaxRegion` types below are illustrative; adapt them to the persistence and model types in use.

### Repository with optimistic concurrency (SQL)
```sql
UPDATE orders
SET status = :status, body = :body, version = version + 1
WHERE id = :id AND version = :expected_version;
-- 0 rows affected => concurrent modification; reload and retry or report a conflict
```

### Application service with transactional outbox
```python
def submit_order(order_id: str, uow) -> None:
    with uow:  # one database transaction
        order = uow.orders.get(order_id)
        order.submit()
        uow.orders.save(order)                 # version-checked update
        uow.outbox.add_all(order.pending_events)  # same transaction as the state change
        uow.commit()
# A separate relay publishes outbox rows to the broker and marks them sent.
```
Writing events to an outbox table in the same transaction avoids the dual-write problem where state commits but the message is lost (or vice versa). Consumers must be idempotent because the relay delivers at least once.

### Anti-corruption layer
```python
class LegacyCrmCustomerTranslator:
    """Translates the CRM's flat record into the Billing context's model."""
    def to_billing_customer(self, rec: dict) -> "BillingCustomer":
        return BillingCustomer(
            customer_id=CustomerId(rec["CUST_NO"].strip()),
            billing_email=EmailAddress(rec["EMAIL_1"] or rec["EMAIL_2"]),
            tax_region=TaxRegion.from_legacy_code(rec["REG_CD"]),
        )
```
The rest of Billing never sees CRM field names or codes; when the CRM changes, only the translator changes.
