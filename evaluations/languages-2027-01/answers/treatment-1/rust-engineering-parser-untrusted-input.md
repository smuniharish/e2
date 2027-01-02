# Hardening the telemetry parser against hostile input

## Diagnosis

The input comes from untrusted devices, so every byte, length and count is attacker-controlled. Each of the four patterns is a separate failure:

| Pattern | Consequence with hostile input |
|---|---|
| `slice.try_into().unwrap()` / `&buf[a..b]` | A truncated frame panics. If the caller doesn't catch it, or builds with `panic = "abort"`, one packet takes down the process (DoS). |
| `get_unchecked(i)` in the hot loop | If the index comes from the header or from arithmetic on it, an out-of-range value is **undefined behaviour**: an out-of-bounds read, possible info leak, or miscompilation. The "for speed" claim has never been measured. |
| `Vec::with_capacity(header.count)` | `count = 0xFFFF_FFFF` with 40-byte records asks for ~160 GB before a single record is validated. You get an allocation abort (memory DoS) from a packet of a few bytes. |
| `Box<dyn Error>` with string messages | Callers can't tell "truncated" from "bad version", so they can't decide whether to drop the packet or the device. The message also doesn't say which record or byte offset failed, which makes field debugging hard. |

## Fix 1: a checked cursor instead of `unwrap` and indexing

Put all byte access behind one small reader that returns `Result`. The parser then never indexes a slice directly.

```rust
struct Reader<'a> { buf: &'a [u8], pos: usize }

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], ParseError> {
        let end = self.pos.checked_add(n).ok_or(ParseError::Truncated { offset: self.pos, needed: n })?;
        let s = self.buf.get(self.pos..end)
            .ok_or(ParseError::Truncated { offset: self.pos, needed: n })?;
        self.pos = end;
        Ok(s)
    }
    fn u16_le(&mut self) -> Result<u16, ParseError> {
        let b: [u8; 2] = self.take(2)?.try_into().expect("take(2) returns exactly 2 bytes");
        Ok(u16::from_le_bytes(b))
    }
    fn u32_le(&mut self) -> Result<u32, ParseError> {
        let b: [u8; 4] = self.take(4)?.try_into().expect("take(4) returns exactly 4 bytes");
        Ok(u32::from_le_bytes(b))
    }
    fn remaining(&self) -> usize { self.buf.len() - self.pos }
}
```

The `expect`s that remain state an internal invariant. They are not assumptions about the input, so they are acceptable. You could also use `split_first_chunk::<N>()` (stable since 1.77) and drop them completely, if that fits the MSRV.

## Fix 2: validate the count before allocating

Check the declared count against the bytes that are actually present and against a protocol maximum, using checked arithmetic:

```rust
const MAX_RECORDS: usize = 65_536;           // from the protocol spec
const RECORD_SIZE: usize = 24;

let raw_count = r.u32_le()?;
let count = usize::try_from(raw_count)
    .map_err(|_| ParseError::CountTooLarge { count: u64::from(raw_count) })?;
if count > MAX_RECORDS {
    return Err(ParseError::CountTooLarge { count: u64::from(raw_count) });
}
let needed = count.checked_mul(RECORD_SIZE)
    .ok_or(ParseError::CountTooLarge { count: u64::from(raw_count) })?;
if needed > r.remaining() {
    return Err(ParseError::Truncated { offset: r.pos, needed });
}
let mut records = Vec::with_capacity(count); // now bounded by the actual input size
```

This limits the allocation to the size of the input we actually received, so the attacker has to send the bytes to cause the allocation. If the format can't give an exact size up front, use `Vec::with_capacity(count.min(MAX_PREALLOC))` and let the vector grow.

## Fix 3: remove `unsafe` from the hot loop

After the length check, one safe slice of exactly `needed` bytes can be split into fixed-size chunks. The compiler then proves every access is in bounds and drops the bounds checks itself:

```rust
let body = r.take(needed)?;
for (i, chunk) in body.chunks_exact(RECORD_SIZE).enumerate() {
    let chunk: &[u8; RECORD_SIZE] = chunk.try_into().expect("chunks_exact yields RECORD_SIZE");
    records.push(Record::decode(chunk).map_err(|e| ParseError::Record { index: i, source: e })?);
}
```

`Record::decode` takes `&[u8; 24]`, so indexing with constants (`chunk[0..4]`) is checked at compile time and costs nothing at runtime. Add `#![forbid(unsafe_code)]` to the crate. If a benchmark later shows a real gap, bring `unsafe` back only in a tiny module with a `# Safety` contract, a `// SAFETY:` comment, and Miri coverage, and only with the measured numbers recorded in the PR.

## Fix 4: a typed, contextual error

```rust
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ParseError {
    #[error("input truncated at offset {offset}: needed {needed} more bytes")]
    Truncated { offset: usize, needed: usize },
    #[error("unsupported version {0}")]
    UnsupportedVersion(u16),
    #[error("record count {count} exceeds limit")]
    CountTooLarge { count: u64 },
    #[error("invalid record {index}")]
    Record { index: usize, #[source] source: RecordError },
}
```

Callers can now match on variants, for example to rate-limit a device that keeps sending `CountTooLarge`. The source chain keeps both the record index and the underlying field error. Changing the public return type from `Box<dyn Error>` is a **semver-breaking** change, so it needs a major version bump (or a minor bump for 0.x). Don't put raw payload bytes in error messages, because they can end up in logs.

## Verification

1. **Regression unit tests.** Write these first and watch them fail against the old code. Cover: empty input, a header only, `count = u32::MAX` with a 12-byte buffer (must return `CountTooLarge` without a large allocation), truncation in the middle of a record, and an unknown version.
2. **Property test** (proptest). `parse(&arbitrary_bytes)` never panics. `parse(encode(x)) == x` for valid frames.
3. **Fuzzing.** Run `cargo fuzz` with a `parse(data)` target, with `-rss_limit_mb=256` so an oversized allocation shows up as a failure. Seed the corpus with real captures and run it in CI nightly. This is the main evidence of robustness.
4. **Lints.** Run `cargo clippy --all-targets -- -D warnings` with `clippy::unwrap_used`, `clippy::indexing_slicing` and `clippy::arithmetic_side_effects` set to warn in the parser module. Add `#![forbid(unsafe_code)]`.
5. **Performance.** Write a criterion benchmark comparing the old and new parser on realistic frames in a `--release` build. I expect `chunks_exact` with fixed-size arrays to be within noise of `get_unchecked`, but the numbers should decide. If the original had no benchmark, record a baseline before the change.
6. Run `cargo test`, `cargo fmt --check` and `cargo doc`, and report the actual results.

## Trade-offs and uncertainty

- The up-front length checks add a few comparisons per frame, which is negligible next to the per-record work. Rejecting bad frames early also saves time under attack.
- `MAX_RECORDS` and `RECORD_SIZE` are assumptions. Take them from the real protocol spec. If records are variable-length, drop the `needed` check and rely on per-record `take` calls plus the capped preallocation.
- I haven't seen the actual code, so decide whether panics should also be contained at the service boundary (`catch_unwind` per packet). Only do that as defence in depth, never as a substitute for the fixes above.
- The error-type change affects API compatibility, so plan the version bump and tell downstream users.
