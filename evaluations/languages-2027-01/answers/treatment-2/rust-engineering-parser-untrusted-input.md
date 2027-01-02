# Hardening the telemetry parser against hostile input

## Diagnosis

The input comes from untrusted devices, so every byte, length and count is attacker-controlled. Each of the four patterns has a concrete failure mode:

| Pattern | Hostile input | Effect |
|---|---|---|
| `buf[a..b].try_into().unwrap()` | Truncated frame | Panic. In a service this kills the task or the whole process (`panic = "abort"`), which is a remote DoS |
| `get_unchecked(i)` in the hot loop | `count` or an offset larger than the buffer | **Undefined behaviour**: an out-of-bounds read can leak memory or corrupt later logic. It is not just a crash |
| `Vec::with_capacity(header.count)` | `count = u32::MAX` in a 16-byte packet | Allocates gigabytes before reading any record. You get an OOM abort or a memory-exhaustion DoS |
| `Box<dyn Error>` built from strings | Any malformed frame | Callers can't tell "truncated" from "bad version" from "too many records", and you lose the offset and the underlying cause |

Also check arithmetic such as `count * RECORD_SIZE` and `offset + len`. In release builds integer overflow wraps silently unless `overflow-checks` is enabled, and a wrapped value can pass a bounds check it should fail.

The `get_unchecked` was never benchmarked, so nothing shows it gains anything. Safe code written well usually lets the compiler remove the bounds checks anyway.

## Fix 1: a typed, matchable error with context

```rust
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    #[error("truncated input at offset {offset}: needed {needed} bytes, had {available}")]
    Truncated { offset: usize, needed: usize, available: usize },
    #[error("unsupported version {0}")]
    UnsupportedVersion(u8),
    #[error("record count {count} exceeds limit {max}")]
    TooManyRecords { count: u32, max: u32 },
    #[error("declared length overflows")]
    LengthOverflow,
    #[error("record {index}: invalid kind {kind}")]
    InvalidRecord { index: u32, kind: u8 },
}
```

Callers can now `match` and map errors to metrics, quarantine or rejection. Keep `Box<dyn Error>`/`anyhow` only at the binary's top level.

## Fix 2: a checked cursor instead of `unwrap()` on slices

Put all bounds checking in one small reader so no other code indexes the raw buffer:

```rust
struct Reader<'a> { buf: &'a [u8], pos: usize }

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], ParseError> {
        let end = self.pos.checked_add(n).ok_or(ParseError::LengthOverflow)?;
        let s = self.buf.get(self.pos..end).ok_or(ParseError::Truncated {
            offset: self.pos, needed: n, available: self.buf.len() - self.pos,
        })?;
        self.pos = end;
        Ok(s)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], ParseError> {
        // take(N) returned exactly N bytes, so this conversion cannot fail.
        Ok(self.take(N)?.try_into().expect("take returned N bytes"))
    }
    fn u8(&mut self) -> Result<u8, ParseError> { Ok(self.array::<1>()?[0]) }
    fn u32_le(&mut self) -> Result<u32, ParseError> { Ok(u32::from_le_bytes(self.array()?)) }
    fn u64_le(&mut self) -> Result<u64, ParseError> { Ok(u64::from_le_bytes(self.array()?)) }
}
```

The one remaining `expect` protects an internal invariant that `take` guarantees. It doesn't depend on the input. If you want none at all, the `zerocopy` or `bytes` crates give the same reader without it.

## Fix 3: validate the header before allocating

```rust
const RECORD_SIZE: usize = 13;           // kind u8 + ts u64 + value u32
const MAX_RECORDS: u32 = 65_536;         // protocol/product limit; make it configurable

pub fn parse(buf: &[u8]) -> Result<Frame, ParseError> {
    let mut r = Reader { buf, pos: 0 };
    let version = r.u8()?;
    if version != 1 { return Err(ParseError::UnsupportedVersion(version)); }
    let count = r.u32_le()?;
    if count > MAX_RECORDS {
        return Err(ParseError::TooManyRecords { count, max: MAX_RECORDS });
    }
    let body_len = (count as usize).checked_mul(RECORD_SIZE).ok_or(ParseError::LengthOverflow)?;
    let body = r.take(body_len)?;         // fails *before* allocation if the bytes aren't there

    let mut records = Vec::with_capacity(count as usize); // now bounded by real input size
    for (index, chunk) in (0u32..).zip(body.chunks_exact(RECORD_SIZE)) {
        records.push(parse_record(index, chunk)?);
    }
    Ok(Frame { version, records })
}
```

There are two limits. One is a hard policy cap, `MAX_RECORDS`. The other is a proof that the buffer actually holds `count * RECORD_SIZE` bytes. Together they make the allocation proportional to bytes already received. If the format streams records and you can't check the body length up front, use `Vec::with_capacity(count.min(SOME_SMALL_CAP))` and let the vector grow as records actually arrive.

## Fix 4: remove `get_unchecked` from the hot loop

`chunks_exact(RECORD_SIZE)` yields slices whose length the compiler knows. Fixed-index reads or `try_into::<[u8; N]>()` on those slices are then bounds-check-free in optimised builds:

```rust
fn parse_record(index: u32, c: &[u8]) -> Result<Record, ParseError> {
    let kind = c[0];
    let ts = u64::from_le_bytes(c[1..9].try_into().expect("chunks_exact len"));
    let value = u32::from_le_bytes(c[9..13].try_into().expect("chunks_exact len"));
    let kind = Kind::try_from(kind).map_err(|_| ParseError::InvalidRecord { index, kind })?;
    Ok(Record { kind, ts, value })
}
```

Add `#![forbid(unsafe_code)]` to the parser crate or module so nobody adds `unsafe` back without a review. If a benchmark later shows a real, significant gain from `unsafe`, put it in a tiny function with a `# Safety` contract and a `// SAFETY:` justification tied to a length check done just above it, and run it under Miri.

## Verification

1. **Regression unit tests**, one per hostile case. Each should panic or misbehave on the old code and return `Err` on the new code:
   ```rust
   #[test] fn truncated_header() { assert!(matches!(parse(&[1, 0]), Err(ParseError::Truncated { .. }))); }
   #[test] fn huge_count_small_buffer() {
       let mut b = vec![1]; b.extend(u32::MAX.to_le_bytes());
       assert!(matches!(parse(&b), Err(ParseError::TooManyRecords { .. })));
   }
   #[test] fn count_claims_more_than_present() { /* count=10, body for 2 -> Truncated, no big alloc */ }
   ```
2. **Property tests** (proptest): `parse(&arbitrary_bytes)` never panics. `parse(encode(frame)) == Ok(frame)` for generated valid frames.
3. **Fuzzing**: a `cargo fuzz` target calling `parse`, run in CI for a fixed time and seeded with real captured frames. Pass `-rss_limit_mb` so the fuzzer reports any oversized allocation as a failure.
4. **Miri**: `cargo +nightly miri test` confirms no UB on the paths the tests run. This matters if any `unsafe` is left in the crate.
5. **Performance**: a criterion benchmark over realistic frames (small, typical, maximum size) comparing the old and new parser. Check `cargo asm` or a profiler if you need to confirm the bounds checks were removed. Report throughput numbers. Don't just assert "acceptable".
6. **Gates**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` with `clippy::unwrap_used`, `clippy::indexing_slicing` and `clippy::arithmetic_side_effects` set to warn for this module, then `cargo test`.

## Trade-offs and uncertainty

- The checked code may cost a few percent in a microbenchmark. In exchange you remove undefined behaviour and remote-panic vectors. With `chunks_exact`, the difference is usually within noise, but measure it.
- The right `MAX_RECORDS` value is a product or protocol decision. Too low rejects legitimate bursts and too high weakens the DoS bound. Also enforce a maximum frame size at the transport layer.
- Changing the public error type is a semver-breaking change for library consumers, so ship it in a major (or `0.x` minor) release with migration notes.
- The record layout above is illustrative. Replace it with the real format specification.
