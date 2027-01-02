# Hardening the telemetry parser against hostile input

## Diagnosis

Each of the four patterns is a way for a malicious device to hurt the host:

| Defect | What an attacker gets |
|---|---|
| `bytes[a..b].try_into().unwrap()` on every field | A truncated frame panics the parser. In a service that takes down the task or the process (with `panic = "abort"`). That is a remote DoS. |
| `unsafe { *buf.get_unchecked(i) }` in the hot loop | If the index comes from the header or from a length field that was not checked, this is an out-of-bounds read: undefined behaviour and possible information disclosure. No benchmark shows it is needed. |
| `Vec::with_capacity(header.count)` | A header that claims `count = u32::MAX` with 24-byte records asks for about 100 GB. That aborts the process with an allocation failure, or the OOM killer takes it. This is a memory DoS from a 16-byte packet. |
| `Box<dyn Error>` built from strings | Callers cannot tell "truncated" from "unsupported version" from "too many records". Logs have no offset or field name, so triage is guesswork. |

Rule: nothing derived from the input gets `unwrap`, unchecked indexing, unchecked arithmetic or unbounded allocation. Every failure becomes a typed `Err`.

## Fix 1: a typed error with context

```rust
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    #[error("truncated input: needed {needed} bytes at offset {offset}, {available} available")]
    Truncated { offset: usize, needed: usize, available: usize },
    #[error("bad magic {found:#010x}")]
    BadMagic { found: u32 },
    #[error("unsupported version {0}")]
    UnsupportedVersion(u16),
    #[error("record count {count} exceeds limit {limit}")]
    TooManyRecords { count: u64, limit: u64 },
    #[error("declared payload length {declared} does not match actual {actual}")]
    LengthMismatch { declared: u64, actual: u64 },
    #[error("invalid record kind {kind} at index {index}")]
    InvalidKind { index: usize, kind: u8 },
}
```

Callers can now `match` on these variants, for example to count malformed frames per device. Tests can also assert the exact failure. This is a public API change (the return type changes from `Box<dyn Error>`), so it needs a semver-major bump or `0.x` minor bump. `#[non_exhaustive]` lets variants be added later.

## Fix 2: a bounds-checked cursor instead of `unwrap`

Keep all slicing in one small reader so no other code indexes the raw buffer:

```rust
struct Reader<'a> { buf: &'a [u8], pos: usize }

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self { Self { buf, pos: 0 } }

    fn take(&mut self, n: usize) -> Result<&'a [u8], ParseError> {
        let end = self.pos.checked_add(n).filter(|&e| e <= self.buf.len())
            .ok_or(ParseError::Truncated {
                offset: self.pos, needed: n, available: self.buf.len() - self.pos,
            })?;
        let s = &self.buf[self.pos..end]; // in bounds: end <= len checked above
        self.pos = end;
        Ok(s)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], ParseError> {
        let s = self.take(N)?;
        // Cannot fail: take(N) returned exactly N bytes.
        Ok(s.try_into().expect("take returned N bytes"))
    }
    fn u16_le(&mut self) -> Result<u16, ParseError> { Ok(u16::from_le_bytes(self.array()?)) }
    fn u32_le(&mut self) -> Result<u32, ParseError> { Ok(u32::from_le_bytes(self.array()?)) }
    fn remaining(&self) -> usize { self.buf.len() - self.pos }
}
```

The one remaining `expect` states a local invariant. It does not depend on the input. Enable `clippy::unwrap_used = "warn"` and `clippy::indexing_slicing` on the parser module so new unchecked access fails review.

## Fix 3: validate the header before allocating

```rust
pub const RECORD_SIZE: usize = 24;
pub const MAX_RECORDS: u64 = 65_536; // product limit; make it configurable if needed

pub fn parse(buf: &[u8]) -> Result<Frame, ParseError> {
    let mut r = Reader::new(buf);
    let magic = r.u32_le()?;
    if magic != MAGIC { return Err(ParseError::BadMagic { found: magic }); }
    let version = r.u16_le()?;
    if version != 1 { return Err(ParseError::UnsupportedVersion(version)); }
    let count = u64::from(r.u32_le()?);

    if count > MAX_RECORDS {
        return Err(ParseError::TooManyRecords { count, limit: MAX_RECORDS });
    }
    // The bytes must actually be present, so the claim is bounded by real input size.
    let needed = count.checked_mul(RECORD_SIZE as u64)
        .ok_or(ParseError::TooManyRecords { count, limit: MAX_RECORDS })?;
    if needed != r.remaining() as u64 {
        return Err(ParseError::LengthMismatch { declared: needed, actual: r.remaining() as u64 });
    }

    let mut records = Vec::with_capacity(count as usize); // bounded by both checks
    for index in 0..count as usize {
        records.push(Record::parse(r.take(RECORD_SIZE)?, index)?);
    }
    Ok(Frame { version, records })
}
```

There are two independent limits: a hard policy cap, and "the declared size must match the bytes we actually received". Either one alone stops the allocation bomb. Together they also reject trailing garbage. If the format legitimately allows trailing data, change `!=` to `>` and document it. For a streaming reader where the bytes are not in memory yet, use only the cap, and cap capacity with `min(count, CHUNK)`, then let `push` grow the vector.

## Fix 4: remove the `get_unchecked`

Replace the indexed loop with fixed-size chunks. The compiler can prove these are in bounds, so no checks remain in the loop body:

```rust
let body = r.take(needed as usize)?;
let records = body
    .chunks_exact(RECORD_SIZE)
    .enumerate()
    .map(|(i, c)| Record::parse(c, i))
    .collect::<Result<Vec<_>, _>>()?;
```

Inside `Record::parse`, use `Reader` again or destructure the chunk with `<[u8; RECORD_SIZE]>::try_from(c)`. After that, fields are plain array indices with constant offsets, and their bounds checks fold away. Add `#![forbid(unsafe_code)]` to the parser crate or module. If a profile later shows that a specific check matters, bring `unsafe` back only in a tiny function with a `// SAFETY:` comment that points to the preceding length check. It must also come with a criterion benchmark that shows the gain and a Miri run over its tests.

## Verification

1. **Regression unit tests** for each hostile case, asserting the exact variant:
   ```rust
   #[test] fn truncated_header() {
       assert!(matches!(parse(&[0x7f, 0x45]), Err(ParseError::Truncated { .. })));
   }
   #[test] fn huge_count_rejected_without_allocating() {
       let mut f = header(1, u32::MAX); // helper builds a valid header
       assert!(matches!(parse(&f), Err(ParseError::TooManyRecords { .. })));
       f = header(1, 10); // claims 10 records, supplies none
       assert!(matches!(parse(&f), Err(ParseError::LengthMismatch { .. })));
   }
   ```
2. **Property tests** (proptest): `parse(arbitrary_bytes)` never panics, and `parse(encode(frame)) == Ok(frame)` for generated valid frames.
3. **Fuzzing**: a `cargo fuzz` target calls `parse(data)` and discards the result. Run it in CI for a fixed time budget (for example 10 minutes) with `-rss_limit_mb=256`, so an allocation bomb shows up as a crash. Seed the corpus with real captured frames.
4. **Miri**: `cargo +nightly miri test`. This should be trivially clean now that the code has no `unsafe`. Keep it in CI in case `unsafe` is added again.
5. **Gates**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (with `unwrap_used` and `indexing_slicing` enabled for the module), `cargo test`.
6. **Performance**: a criterion benchmark that parses a realistic 10k-record frame, comparing the old branch with the new one. I expect the difference to be within noise, because `chunks_exact` plus constant-offset array access removes the same checks `get_unchecked` skipped. This is an expectation until measured.

## Trade-offs and uncertainty

- `MAX_RECORDS` is a product decision. Set it from the largest legitimate frame, with headroom, and log rejections so a too-tight limit shows up.
- The typed error breaks the API for existing callers. You could keep a thin `Box<dyn Error>` wrapper for one release.
- If the parser runs in a `no_std` or embedded context, drop `thiserror` and write the `Display` impl by hand. The design is otherwise the same.
- I have assumed little-endian, fixed-size records. Variable-length records need the same approach per record: read the length, check it against `remaining()`, then `take`.
