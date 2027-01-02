# Hardening a Rust binary telemetry parser against hostile input

## Diagnosis

Every byte this parser reads comes from a device you don't trust, so any path an attacker can reach must not panic, must not cause undefined behaviour, and must not let the attacker control how much memory gets allocated. The current code gets all three wrong:

1. **`unwrap()` on slice conversions.** For example, `buf[off..off+4].try_into().unwrap()`. A truncated packet either panics on an out-of-range index or panics in the unwrap. With `panic = "abort"`, or with no `catch_unwind` at the boundary, a single malformed packet kills the process. That is a remote denial of service.
2. **`get_unchecked` in the hot loop.** This is only sound if the indices have been proven in bounds. If the proof depends on header fields, the attacker controls it, and out-of-bounds reads are undefined behaviour and possibly an information leak. There is also no benchmark showing the unsafe code is faster. LLVM usually removes bounds checks when the loop is written over a slice it has already checked, or with `chunks_exact`.
3. **`Vec::with_capacity(header.count)`.** A header that says `count = u32::MAX`, or `u64::MAX` on 64-bit, reserves gigabytes before a single record has been checked. The result is an abort on allocation failure or OOM-killer pressure. It is a cheap amplification attack: a few bytes in, gigabytes reserved.
4. **`Box<dyn Error>` built from strings.** Callers can't match on error kinds. There is no offset or field context to help triage bad devices, and string formatting on the error path is wasted work.

## Fixes

### 1. A typed error with context

```rust
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("truncated input at offset {offset}: need {needed} bytes, have {available}")]
    Truncated { offset: usize, needed: usize, available: usize },
    #[error("unsupported version {0}")]
    BadVersion(u8),
    #[error("record count {count} exceeds limit {limit}")]
    TooManyRecords { count: u64, limit: u64 },
    #[error("declared count {count} does not fit in {available} payload bytes")]
    CountMismatch { count: u64, available: usize },
    #[error("invalid record kind {kind} at index {index}")]
    BadRecord { index: usize, kind: u8 },
}
```

The error type is `#[non_exhaustive]`-ready, cheap to build, and callers can match on it. If you don't want the `thiserror` dependency, write the `Display` impls by hand.

### 2. A panic-free cursor instead of unwraps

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
        Ok(self.take(N)?.try_into().expect("len checked"))
    }
    fn u32_le(&mut self) -> Result<u32, ParseError> { Ok(u32::from_le_bytes(self.array()?)) }
}
```

Every offset calculation uses `checked_add`, so it can't wrap on 32-bit targets. The one remaining `expect` is provably unreachable and documented as such. You could instead use `split_first_chunk::<N>()` (stable since Rust 1.77), which returns `Option<(&[u8; N], &[u8])>` and needs no expect at all.

### 3. Validate the count against a limit and against the real input length

```rust
const MAX_RECORDS: u64 = 1 << 20;          // product limit, make configurable
const RECORD_SIZE: usize = 16;

let count = r.u32_le()? as u64;
if count > MAX_RECORDS {
    return Err(ParseError::TooManyRecords { count, limit: MAX_RECORDS });
}
let remaining = r.buf.len() - r.pos;
let needed = (count as usize).checked_mul(RECORD_SIZE)
    .filter(|&n| n <= remaining)
    .ok_or(ParseError::CountMismatch { count, available: remaining })?;
let payload = r.take(needed)?;
let mut out = Vec::with_capacity(count as usize); // now bounded by input size
```

Capacity now grows at most linearly with the bytes the attacker actually sent. For variable-length records, where you can't precompute the size, cap the pre-allocation with `Vec::with_capacity(count.min(remaining / MIN_RECORD_SIZE))` and let the vector grow. Or use `try_reserve` and map the failure to an error.

### 4. Remove `unsafe` from the hot loop

```rust
for (index, rec) in payload.chunks_exact(RECORD_SIZE).enumerate() {
    let ts   = u64::from_le_bytes(rec[0..8].try_into().unwrap_or([0; 8]));
    let kind = rec[8];
    let val  = f32::from_le_bytes(rec[12..16].try_into().unwrap_or([0; 4]));
    let kind = Kind::try_from(kind).map_err(|_| ParseError::BadRecord { index, kind })?;
    out.push(Record { ts, kind, val });
}
```

`chunks_exact` yields `&[u8]` slices of exactly `RECORD_SIZE` bytes. With constant indices, LLVM proves the bounds and removes the checks, and the fallbacks are dead code. A cleaner option is `let (hdr, rest) = rec.split_first_chunk::<8>()`, or the `zerocopy` / `bytemuck` crates to view `#[repr(C, packed)]` structs safely. Add `#![forbid(unsafe_code)]` at the crate root so unsafe code can't come back without review.

If a benchmark later shows a real gain from unsafe code, keep it in one small function with a `// SAFETY:` comment that ties the invariant to a check made in the *same* function, not to header data.

## Verification

- **Unit tests** for each error variant: an empty buffer, a header truncated by one byte, `count = u32::MAX`, count × size overflow, a count larger than the payload, an unknown record kind, and an exact-fit buffer. Assert the exact `ParseError`, offsets included.
- **Property tests** (`proptest`): for any `Vec<u8>`, `parse()` never panics. A round-trip test `parse(encode(x)) == x` checks that valid data still parses.
- **Fuzzing** with `cargo fuzz` (libFuzzer):
  ```rust
  fuzz_target!(|data: &[u8]| { let _ = telemetry::parse(data); });
  ```
  Run it with `-rss_limit_mb=256` so an oversized allocation shows up as a crash. Seed the corpus with real captures. Run it in CI for a fixed time (for example 5 minutes per PR, longer nightly).
- **Miri** (`cargo +nightly miri test`) confirms there is no UB if any unsafe code remains.
- **Lints**: `clippy::unwrap_used`, `clippy::indexing_slicing` and `clippy::arithmetic_side_effects`, set to deny in the parser module.
- **Benchmark** with `criterion`, on realistic payloads, before and after. This replaces guessing about speed with evidence. In my experience the `chunks_exact` version is usually within noise of the `get_unchecked` version. I haven't measured your workload, so treat this as a hypothesis to confirm.

## Trade-offs and uncertainty

- `MAX_RECORDS` is a product decision. Too low rejects legitimate large batches; too high weakens the memory bound. Make it a parser config field with a safe default.
- Tying the allocation to the input length assumes a fixed minimum record size. If records can be zero-length, you need an explicit count cap.
- A streaming (incremental) parser would remove the need to buffer whole packets. It is more complex and only worth it if packets are large.
- Rejecting the whole packet on the first bad record is simpler and safer than skipping bad records. If devices are known to be flaky, partial acceptance may be wanted; if so, make it an explicit, tested mode.
- Whether the panic path can be reached in production depends on the profile's `panic` setting and on how the caller isolates parsing. I haven't seen either.
