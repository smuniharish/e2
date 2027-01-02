# Hardening the telemetry parser against hostile input

## Diagnosis

The input comes from devices we don't control, so every byte has to be treated as hostile. Four defects make the parser unsafe:

1. **`unwrap()` on slice conversions.** `buf[off..off+4].try_into().unwrap()` panics when the input is truncated. A short packet then becomes a denial of service. With `panic = "abort"` it kills the process, and even with unwinding it can poison locks or kill worker threads.
2. **`get_unchecked` in the hot loop.** If any index comes from header data, or from arithmetic on it, this is undefined behaviour. An attacker could read out of bounds, leak memory, or cause worse. Nobody has measured a speed gain, so we're carrying real risk for a guessed benefit.
3. **`Vec::with_capacity(header.count)`.** A 12-byte packet that claims `count = u32::MAX` makes us reserve gigabytes up front. That either aborts on allocation failure or exhausts memory.
4. **Context-free `Box<dyn Error>` strings.** Callers can't tell a truncation from a bad magic number or an unsupported version. They can't match on the error, and operators can't see where in the packet parsing failed.

## Fixes

### 1. A typed error with context

```rust
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("truncated input at offset {offset}: needed {needed} bytes, {available} available")]
    Truncated { offset: usize, needed: usize, available: usize },
    #[error("bad magic {found:#010x}")]
    BadMagic { found: u32 },
    #[error("unsupported version {0}")]
    UnsupportedVersion(u8),
    #[error("record count {count} exceeds limit {limit}")]
    TooManyRecords { count: u32, limit: u32 },
    #[error("record {index}: invalid kind {kind}")]
    InvalidRecord { index: u32, kind: u8 },
    #[error("{trailing} trailing bytes after last record")]
    TrailingBytes { trailing: usize },
}
```

The error is `Clone`/`PartialEq`-friendly, so tests can assert on exact variants. `thiserror` adds no runtime cost. If you don't want the dependency, write the `Display` impl by hand.

### 2. A bounds-checked cursor instead of `unwrap`

```rust
struct Reader<'a> { buf: &'a [u8], pos: usize }

impl<'a> Reader<'a> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], ParseError> {
        let end = self.pos.checked_add(N).filter(|&e| e <= self.buf.len())
            .ok_or(ParseError::Truncated { offset: self.pos, needed: N, available: self.buf.len() - self.pos })?;
        let arr: [u8; N] = self.buf[self.pos..end].try_into().expect("length checked above");
        self.pos = end;
        Ok(arr)
    }
    fn u8(&mut self) -> Result<u8, ParseError> { Ok(self.take::<1>()?[0]) }
    fn u16_le(&mut self) -> Result<u16, ParseError> { Ok(u16::from_le_bytes(self.take()?)) }
    fn u32_le(&mut self) -> Result<u32, ParseError> { Ok(u32::from_le_bytes(self.take()?)) }
    fn remaining(&self) -> usize { self.buf.len() - self.pos }
}
```

The `expect` that's left is provably unreachable because the length check happens just before it. A simpler option is `split_first_chunk::<N>()` (stable since Rust 1.77), which returns `Option<(&[u8; N], &[u8])>` and needs no `expect` at all:

```rust
let (head, rest) = self.buf[self.pos..].split_first_chunk::<N>().ok_or(/* Truncated */)?;
```

### 3. Bound allocation by what the input can actually hold

```rust
const RECORD_SIZE: usize = 16;
const MAX_RECORDS: u32 = 1 << 20; // policy limit, tune to the protocol

let count = r.u32_le()?;
if count > MAX_RECORDS {
    return Err(ParseError::TooManyRecords { count, limit: MAX_RECORDS });
}
let needed = (count as usize).checked_mul(RECORD_SIZE)
    .ok_or(ParseError::TooManyRecords { count, limit: MAX_RECORDS })?;
if needed > r.remaining() {
    return Err(ParseError::Truncated { offset: r.pos, needed, available: r.remaining() });
}
let mut records = Vec::with_capacity(count as usize); // now bounded by input length
```

This caps allocation at roughly the size of the input buffer, and we reject a lying header before allocating anything. If records are variable-length, don't pre-reserve from the header. Use `Vec::with_capacity(count.min(r.remaining() / MIN_RECORD_SIZE))`, or just let the `Vec` grow.

### 4. Remove `get_unchecked` and let the compiler elide checks

```rust
let body = &buf[r.pos..r.pos + needed];
for (index, chunk) in body.chunks_exact(RECORD_SIZE).enumerate() {
    let chunk: &[u8; RECORD_SIZE] = chunk.try_into().unwrap(); // infallible: chunks_exact
    let kind = chunk[0];
    let ts = u64::from_le_bytes(chunk[1..9].try_into().unwrap());
    let value = f32::from_le_bytes(chunk[9..13].try_into().unwrap());
    if kind > MAX_KIND {
        return Err(ParseError::InvalidRecord { index: index as u32, kind });
    }
    records.push(Record { kind, ts, value });
}
```

With `chunks_exact` and constant sub-ranges of a fixed-size array, LLVM can prove every index is in range and removes the checks. This is usually as fast as the `unsafe` version. The `unwrap`s here are infallible because the lengths are compile-time constants. You could also write a `fn read_u64(a: &[u8; 16], off: usize)` helper. Add `#![forbid(unsafe_code)]` to the crate, or `#![deny(unsafe_code)]` with a documented exception.

Finally, reject trailing bytes (or explicitly allow them), and return `Result<Packet, ParseError>` from the public API.

## Verification

- **Unit tests** for each error variant: empty input, input truncated at every offset (`for n in 0..valid.len() { assert!(parse(&valid[..n]).is_err()) }`), a header with `count = u32::MAX` (must return `TooManyRecords` quickly without allocating), bad magic, trailing bytes, and a valid round-trip.
- **Property tests** (`proptest`): `parse(arbitrary bytes)` never panics. Also `parse(encode(x)) == Ok(x)` for generated valid packets.
- **Fuzzing** with `cargo fuzz` using `fuzz_target!(|data: &[u8]| { let _ = parse(data); })`. Run it in CI for a bounded time and keep the corpus. Set `-rss_limit_mb=256` so oversized allocations show up as failures.
- **Miri** (`cargo +nightly miri test`) on the unit tests. This confirms no UB remains, which matters if any `unsafe` is ever reintroduced.
- **Benchmarks** with `criterion`: compare the old and new versions on realistic packet sizes. Look at `cargo asm` or `cargo-show-asm` for the loop to confirm the bounds checks were elided. Only consider `unsafe` if the benchmark shows a material regression (for example more than 5% end to end). If you do, encapsulate it behind one safe function with a `// SAFETY:` proof and keep Miri and fuzz coverage on it.
- **Clippy**: turn on `clippy::unwrap_used`, `clippy::indexing_slicing` (for the parser module) and `clippy::arithmetic_side_effects` so the issues don't creep back.

## Trade-offs and uncertainty

- `MAX_RECORDS` is a policy decision. Set it from the protocol spec and the largest legitimate device payload, and make it configurable if deployments differ.
- Checking `needed <= remaining` assumes fixed-size records. For variable-length records, validate each record as it's read and bound total work or time.
- The zero-copy alternative (`zerocopy` or `bytemuck` with `#[repr(C, packed)]` structs) can be faster, but it adds a dependency and brings alignment and endianness concerns. It's only worth it if profiling calls for it.
- I haven't measured the performance claim here. Safe iterator code is usually within noise of unchecked indexing, but run the criterion benchmark on your real data to confirm.
