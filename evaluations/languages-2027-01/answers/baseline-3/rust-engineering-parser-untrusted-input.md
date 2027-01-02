# Hardening a Rust binary telemetry parser against hostile input

## Diagnosis

The input comes from devices you don't control, so treat every byte as adversarial. There are four defects:

1. **`unwrap()` on slice conversions.** `buf[off..off+4].try_into().unwrap()` panics on truncated input. A panic is a denial of service. If the library is built with `panic = "abort"`, or the panic crosses an FFI boundary, it also kills the process.
2. **`get_unchecked` in the hot loop.** If the loop bound comes from the header (`count`) and not from the buffer length, a lying header causes an out-of-bounds read. That is undefined behaviour and a possible information leak. It was added "for speed" with no benchmark, so nobody showed it was needed.
3. **`Vec::with_capacity(header.count)`.** An attacker sends `count = 0xFFFF_FFFF` in a 16-byte packet. The allocator tries to reserve gigabytes and either aborts the process (Rust's OOM handling aborts) or exhausts memory. This is an amplification attack: a few bytes in, gigabytes reserved.
4. **`Box<dyn Error>` strings with no context.** Callers can't match on the error kind, can't tell truncation from a bad version, and logs don't show the offset where parsing failed.

## Fix

### 1. Typed errors with context

```rust
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    #[error("truncated input at offset {offset}: needed {needed} bytes, {available} available")]
    Truncated { offset: usize, needed: usize, available: usize },
    #[error("unsupported version {0}")]
    UnsupportedVersion(u8),
    #[error("record count {count} exceeds limit {limit}")]
    TooManyRecords { count: u32, limit: u32 },
    #[error("declared count {count} inconsistent with payload length {len}")]
    CountMismatch { count: u32, len: usize },
    #[error("invalid record kind {kind} at record {index}")]
    InvalidKind { kind: u8, index: usize },
}
```

With `#[non_exhaustive]` you can add variants later without a breaking change. If you don't want the `thiserror` dependency, write the `Display` impl by hand; it is about 20 lines.

### 2. A cursor that cannot panic

```rust
struct Reader<'a> { buf: &'a [u8], pos: usize }

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], ParseError> {
        let end = self.pos.checked_add(n).filter(|&e| e <= self.buf.len())
            .ok_or(ParseError::Truncated { offset: self.pos, needed: n,
                   available: self.buf.len().saturating_sub(self.pos) })?;
        let s = &self.buf[self.pos..end];
        self.pos = end;
        Ok(s)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], ParseError> {
        // take(N) guarantees len == N, so this conversion cannot fail
        Ok(self.take(N)?.try_into().expect("length checked"))
    }
    fn u32_le(&mut self) -> Result<u32, ParseError> { Ok(u32::from_le_bytes(self.array()?)) }
    fn u8(&mut self) -> Result<u8, ParseError> { Ok(self.array::<1>()?[0]) }
    fn remaining(&self) -> usize { self.buf.len() - self.pos }
}
```

The `expect` is the one remaining invariant assertion, and the line above it proves it holds. Use `split_first_chunk` (stable since 1.77) if you prefer to avoid even that.

### 3. Validate the header before allocating

```rust
const RECORD_SIZE: usize = 12;
const MAX_RECORDS: u32 = 1 << 20; // product limit, documented

pub fn parse(buf: &[u8]) -> Result<Packet, ParseError> {
    let mut r = Reader { buf, pos: 0 };
    let version = r.u8()?;
    if version != 1 { return Err(ParseError::UnsupportedVersion(version)); }
    let count = r.u32_le()?;
    if count > MAX_RECORDS {
        return Err(ParseError::TooManyRecords { count, limit: MAX_RECORDS });
    }
    let needed = (count as usize).checked_mul(RECORD_SIZE)
        .ok_or(ParseError::CountMismatch { count, len: buf.len() })?;
    if needed > r.remaining() {
        return Err(ParseError::CountMismatch { count, len: buf.len() });
    }
    // capacity is now bounded by the bytes actually received
    let mut records = Vec::with_capacity(count as usize);
    let body = r.take(needed)?;
    for (index, chunk) in body.chunks_exact(RECORD_SIZE).enumerate() {
        records.push(Record::decode(chunk, index)?);
    }
    Ok(Packet { version, records })
}
```

The key invariant is **allocation ≤ f(bytes actually received)**. Checking `count` against the remaining length bounds memory to roughly the input size. The `MAX_RECORDS` cap is a second layer for streaming variants. If `count` and the buffer length disagree, you can also use `try_reserve` to turn an allocation failure into an error rather than an abort.

### 4. Remove `get_unchecked`: iterators are as fast

`chunks_exact` yields slices whose length is known to the optimizer, so the bounds checks inside `Record::decode` are usually eliminated:

```rust
impl Record {
    fn decode(c: &[u8], index: usize) -> Result<Self, ParseError> {
        let c: &[u8; RECORD_SIZE] = c.try_into().expect("chunks_exact");
        let kind = c[0];
        if kind > 3 { return Err(ParseError::InvalidKind { kind, index }); }
        Ok(Record {
            kind,
            ts: u32::from_le_bytes([c[1], c[2], c[3], c[4]]),
            value: i32::from_le_bytes([c[5], c[6], c[7], c[8]]),
            flags: u16::from_le_bytes([c[9], c[10]]),
        })
    }
}
```

Indexing into a `&[u8; 12]` with constant indices is bounds-checked at compile time, so there is no runtime cost. Add `#![forbid(unsafe_code)]` to the parser crate or module so `unsafe` can't creep back in without a deliberate, reviewed change.

## Verification

- **Unit tests** for each error variant: empty input, truncation at every offset (loop `for n in 0..valid.len() { assert!(parse(&valid[..n]).is_err()) }`), `count = u32::MAX` with a tiny body (assert `TooManyRecords`/`CountMismatch`, and check it returns quickly), bad version, and a bad kind with the correct index.
- **Property test** (`proptest`): `parse(arbitrary bytes)` never panics. Round-trip check: `parse(encode(p)) == Ok(p)`.
- **Fuzzing**: a `cargo fuzz` target `fuzz_target!(|d: &[u8]| { let _ = parse(d); });` run in CI for a fixed time budget, plus a nightly long run. Use `-rss_limit_mb=256` so an allocation amplification shows up as a crash. Keep a seed corpus of valid packets.
- **Miri** on the unit tests: `cargo +nightly miri test`. It has nothing to find once `unsafe` is gone, but it guards against regressions.
- **Benchmark** (`criterion`): compare the old `get_unchecked` version against the new one on realistic packets (for example 1, 100 and 100k records). I expect the difference to be within noise, since the bounds checks are hoisted or eliminated. If a measurable gap remains in a profiled hot path, reintroduce `unsafe` only in one small function with a `// SAFETY:` comment, a `debug_assert!` and a fuzz target.
- **Clippy**: `clippy::unwrap_used`, `clippy::indexing_slicing` (in the parser module) and `clippy::arithmetic_side_effects` set to deny.

## Trade-offs and uncertainty

- `MAX_RECORDS` is a product decision. Set it from real device maxima with headroom, and document it.
- Returning errors in place of panicking changes the API. Callers that relied on a panic, which is unlikely, need updating. Publish this as a minor or major version bump under your semver policy.
- Typed errors add a small enum and possibly a `thiserror` dependency. That is worth it for matchable, loggable failures.
- I'm assuming a fixed-size record layout. With variable-length records, apply the same `Reader::take` checks per record. Enforce a total bytes budget and a nesting depth limit, and never trust internal length fields without checking them against `remaining()`.
- The performance claim is an expectation until the criterion benchmark confirms it on your target CPU.
