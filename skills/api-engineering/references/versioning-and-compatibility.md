# Versioning and compatibility

Freshness: verify OpenAPI, AsyncAPI and tool versions against current project documentation; last reviewed 2026-12.

## 1. Contract-first workflow

1. Write or change the contract (OpenAPI 3.1 or later for HTTP (3.2.1 is the latest published version at review; confirm tool support before adopting it), AsyncAPI 3.x for event channels, `.proto` for gRPC) in the repository next to the implementation.
2. Lint against the organisation style guide (naming, pagination parameters, error responses, security schemes). Spectral-style rulesets are a common way to encode HTTP style rules; buf provides lint and breaking-change checks for protobuf.
3. Review the contract change with at least one consumer and the API owner before code is written.
4. Generate server stubs, client SDKs, mocks and documentation from the contract, or verify the hand-written implementation against it in tests.
5. Run a breaking-change diff against the last released contract in CI; block merges with unapproved breaks.
6. Publish the contract with a changelog entry.

Minimal OpenAPI fragment showing shared error and pagination components:
```yaml
openapi: 3.1.0
info: { title: Orders API, version: 1.4.0 }
paths:
  /v1/orders:
    get:
      operationId: listOrders
      parameters:
        - { name: page_size, in: query, schema: { type: integer, minimum: 1, maximum: 1000, default: 50 } }
        - { name: page_token, in: query, schema: { type: string } }
      responses:
        "200":
          description: A page of orders
          content:
            application/json:
              schema:
                type: object
                required: [items]
                properties:
                  items: { type: array, items: { $ref: "#/components/schemas/Order" } }
                  next_page_token: { type: string }
        default:
          description: Error
          content:
            application/problem+json:
              schema: { $ref: "#/components/schemas/Problem" }
components:
  schemas:
    Problem:
      type: object
      properties:
        type: { type: string, format: uri-reference }
        title: { type: string }
        status: { type: integer }
        detail: { type: string }
        instance: { type: string, format: uri-reference }
    Order:
      type: object
      required: [id, status]
      properties:
        id: { type: string, readOnly: true }
        status: { type: string, description: "Open set; clients must tolerate unknown values" }
```

## 2. Compatibility catalogue

| Change | Request side | Response side |
|---|---|---|
| Add optional field | Compatible | Compatible if clients ignore unknown fields |
| Add required request field | Breaking | n/a |
| Remove or rename field | Breaking | Breaking |
| Change field type or format | Breaking | Breaking |
| Make optional field required | Breaking | Compatible (more data) |
| Make required response field optional or nullable | n/a | Breaking (clients may assume presence) |
| Add enum value | Compatible for requests | Potentially breaking for strict clients; document enums as open from day one |
| Remove enum value | Breaking | Compatible |
| Tighten validation (shorter max length, stricter pattern) | Breaking | n/a |
| Loosen validation | Compatible | n/a, but downstream consumers of the data may break |
| Change default value | Behaviour change; treat as breaking | Treat as breaking |
| Add endpoint or method | Compatible | Compatible |
| Remove endpoint | Breaking | Breaking |
| Change status code for an existing outcome | Breaking | Breaking |
| Change error `type` URIs | Breaking for clients that branch on them | |
| Change pagination default size | Usually compatible; never exceed the documented maximum | |
| Change authorization requirements (new scope required) | Breaking | |
| Change semantics while keeping shape | Breaking even though diff tools miss it | |

Protobuf specifics: never reuse or renumber field tags; mark removed fields `reserved`; adding fields is compatible; changing a field between scalar types is generally breaking; renaming a field changes JSON mapping.

Event specifics: consumers may be months behind; keep old fields until all consumer groups have upgraded; version message types (`order.created.v2`) for breaking changes and dual-publish during migration.

## 3. Versioning strategy

- Major version in the path (`/v1/`) or package name (`orders.v1`) and additive evolution within it.
- Minor and patch changes are not visible in URLs; track them in the contract `info.version` and the changelog.
- Optional date-based or header-based version pinning lets a provider evolve behaviour per client; it requires routing and testing for each supported version and should be used deliberately.
- Support at most two major versions concurrently where possible; each extra version multiplies testing and security maintenance.

## 4. Deprecation process

1. Announce: changelog, documentation banner, direct notice to known consumers, with the replacement and the timeline.
2. Signal in-band: the `Deprecation` response header (RFC 9745) and the `Sunset` header (RFC 8594) with the planned removal date, plus a `Link` to migration documentation.
3. Measure: log and dashboard usage of the deprecated endpoint or field per client identity.
4. Assist: migration guide with before/after examples; SDK releases that use the new path.
5. Escalate: contact remaining heavy users before the sunset date.
6. Brown-outs (optional): short scheduled periods of failure before removal to surface forgotten callers, with prior notice.
7. Remove only when usage is zero or the published date has passed and the decision is approved by the API owner.

## 5. CI checks

| Check | Purpose |
|---|---|
| Contract lint | Enforce style guide consistently |
| Breaking-change diff vs last release | Block accidental breaks; require an explicit approval label for intended ones |
| Contract conformance tests | Implementation responses validate against the schema, including errors |
| Consumer-driven contract tests | Real consumer expectations verified before deploy |
| Example validation | Examples in docs parse and validate against the schema |
| SDK generation smoke test | Contract remains generatable for supported languages |

## 6. Review questions for any API change

- Which consumers are affected, and how fast can each upgrade?
- Is the change compatible under the catalogue above, including semantic changes?
- Are new fields named and typed consistently with existing conventions?
- Are new list endpoints paginated and new writes idempotent?
- Do error responses use existing problem types or add documented new ones?
- Does the change expose new data, and is it authorised per object and field?
- What is the rollback plan if the change misbehaves after release?
