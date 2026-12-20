# Deprecation and removal procedure

A staged procedure for removing anything that has consumers outside the change you are making: public functions, packages, CLI flags, configuration keys, HTTP endpoints, events, feature flags and database columns. Each stage is independently deployable and reversible.

## 1. Stages

| Stage | Actions | Exit criterion |
| --- | --- | --- |
| 0. Decide | confirm the item is obsolete; name the replacement or state there is none; identify consumers; set the timeline per versioning policy; record the decision | decision recorded with owner and dates |
| 1. Announce and mark | add language or protocol deprecation markers; update docs and changelog; publish migration guide; notify known consumers | marker shipped; notice published |
| 2. Instrument | count usage of the deprecated path by consumer and version; alert the owner if usage rises | usage dashboard exists |
| 3. Migrate | help consumers move: codemods, compatibility shims, examples, office hours; migrate internal callers first | internal usage zero; external usage trending down |
| 4. Restrict (optional) | reject new consumers, add warnings at higher severity, or brown-outs (short scheduled failures) where acceptable and announced | usage at or below the agreed threshold |
| 5. Remove | delete in the release allowed by the versioning policy; keep a rollback plan; remove docs, flags, config and infrastructure | removed; monitoring clean for an agreed period |
| 6. Clean up | delete shims, telemetry, allowlist entries, migration guides moved to an archive section | nothing references the removed item |

Timelines depend on audience: an internal function may move through all stages in one change; a public API commonly needs months and at least one major release.

## 2. Versioning rules

- Under semantic versioning, deprecating public API is a backwards-compatible change and goes in a MINOR release; removing it is incompatible and needs a MAJOR release.
- Ship at least one minor release with the deprecation before the major release that removes it, so users can see warnings while still on a compatible version.
- Changelog entries for deprecations name the replacement and the planned removal version.
- For services without version numbers, publish a dated policy (for example "at least N months between deprecation notice and removal") and keep to it.

## 3. Language markers

Freshness: language features and default warning filters change; last reviewed 2026-12.

### Python
- Python 3.13 added a deprecation decorator in the warnings module; it emits DeprecationWarning at call time and is recognised by type checkers. On older versions call warnings.warn with DeprecationWarning and stacklevel=2.
- DeprecationWarning is hidden by default except when triggered by code in the main module; test runners commonly show it. Use FutureWarning when end users (not developers) must see the notice.
- In tests, turn deprecation warnings from your own package into errors to catch internal callers.

### TypeScript and JavaScript
- Mark with the doc-comment deprecated tag and a replacement; editors strike the name through and lint rules can report use. It is not a compile error.

```typescript
/** @deprecated since 2.4 - use parseAmount(); removal planned in 3.0 */
export function toCents(text: string): number {
  return parseAmount(text);
}

export function parseAmount(text: string): number {
  const [whole, frac = ""] = text.split(".");
  return Number(whole) * 100 + Number((frac + "00").slice(0, 2));
}

if (toCents("12.34") !== 1234 || parseAmount("7") !== 700) {
  throw new Error("deprecated wrapper changed behaviour");
}
console.log("deprecated wrapper keeps behaviour");
```

### Rust
- The deprecated attribute takes since and note; any use triggers the deprecated lint warning in downstream code.

```rust
#[deprecated(since = "2.4.0", note = "use parse_amount; removal planned in 3.0.0")]
pub fn to_cents(text: &str) -> u64 {
    parse_amount(text)
}

pub fn parse_amount(text: &str) -> u64 {
    let (whole, frac) = text.split_once('.').unwrap_or((text, ""));
    let frac2: String = format!("{frac}00").chars().take(2).collect();
    whole.parse::<u64>().unwrap() * 100 + frac2.parse::<u64>().unwrap()
}

fn main() {
    #[allow(deprecated)]
    let legacy = to_cents("12.34");
    assert_eq!(legacy, 1234);
    assert_eq!(parse_amount("7"), 700);
    println!("deprecated wrapper keeps behaviour");
}
```

Removing the allow attribute makes the compiler report the use of the deprecated function, which is how downstream crates see the notice.

### Other ecosystems
- Java and Kotlin: the Deprecated annotation (with forRemoval in Java) plus a doc-comment tag naming the replacement.
- C#: the Obsolete attribute with a message; setting its error flag turns use into a compile error for the final stage.
- Go: a paragraph starting "Deprecated:" in the doc comment, which tools and documentation sites recognise.

## 4. HTTP APIs

- Deprecation header (a Standards Track RFC published in 2025): its value is a structured-field date, written as "@" followed by Unix seconds, giving when the resource is or was deprecated. Deprecation does not change the resource's behaviour.
- Link header with relation type "deprecation" points to human-readable deprecation and migration information.
- Sunset header (an earlier informational RFC): an HTTP-date after which the resource is expected to become unavailable. A Link with relation type "sunset" can point to the policy.
- Keep the sunset time on or after the deprecation time, and only remove after the sunset time and when telemetry shows the agreed low usage.

```python
from datetime import datetime, timezone
from email.utils import format_datetime


def deprecation_headers(deprecated_at: datetime, sunset_at: datetime, info_url: str) -> dict[str, str]:
    if sunset_at < deprecated_at:
        raise ValueError("sunset must not precede deprecation")
    return {
        "Deprecation": f"@{int(deprecated_at.timestamp())}",
        "Sunset": format_datetime(sunset_at, usegmt=True),
        "Link": f'<{info_url}>; rel="deprecation"',
    }


h = deprecation_headers(
    datetime(2026, 7, 1, tzinfo=timezone.utc),
    datetime(2027, 1, 31, 23, 59, 59, tzinfo=timezone.utc),
    "https://api.example.com/docs/migrate-v1-orders",
)
assert h["Deprecation"] == "@1782864000"
assert h["Sunset"] == "Sun, 31 Jan 2027 23:59:59 GMT"
print(h)
```

Also record deprecation in machine-readable API descriptions (many specification formats have a deprecated flag on operations and fields) so generated clients warn.

## 5. Feature flag retirement

1. Confirm the flag's value has been constant in every environment for the agreed period and the owner agrees.
2. Replace flag checks with the winning path; delete the losing path and its tests.
3. Remove the flag definition from the flag system after the code change is deployed everywhere (not before, or old code reads a missing flag).
4. Remove dashboards and alerts specific to the flag.

## 6. Database fields and tables (expand-contract)

1. Expand: add the new column or table; write to both old and new (or backfill) while reading from old.
2. Migrate reads to the new structure; verify parity with a comparison job.
3. Stop writing to the old structure; keep it for the rollback window.
4. Archive or back up according to the retention policy; confirm no reports, exports or downstream pipelines read it.
5. Contract: drop the old column or table in a separate change.
Each step must be compatible with the previous and next application versions so rolling deploys and rollbacks stay safe.

## 7. Rollback

- Keep removals small so a revert restores the old behaviour quickly.
- For irreversible steps (dropping data, deleting a published package version), require explicit approval and a tested backup or archive.
- Published package versions should normally be deprecated or yanked rather than deleted, so existing lock files keep working.

## 8. Removal-readiness checklist

- Replacement available and documented, or absence of a replacement communicated.
- Deprecation shipped in a compatible release and visible to consumers.
- Usage telemetry at or below the agreed threshold for the agreed period, covering a full business cycle.
- Known consumers notified, with confirmation from critical ones.
- Removal targeted at a release permitted by the versioning policy.
- Rollback plan and owner identified; data retention decisions recorded.
