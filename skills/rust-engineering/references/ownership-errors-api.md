# Ownership, errors and API design

Worked fixes for common borrow-checker errors, lifetime patterns, error types, iterator idioms and a crate API checklist. Examples target stable Rust with edition 2021 or 2024.

## 1. Borrow-checker fixes

### Mutating a collection while a reference into it is alive (E0502)
```rust
// Does not compile: `first` borrows `v` immutably, then `push` needs `&mut v`.
// let first = &v[0];
// v.push(4);
// println!("{first}");

// Fix A: copy the value out (cheap for Copy types).
let first = v[0];
v.push(4);
println!("{first}");

// Fix B: finish using the reference before mutating (non-lexical lifetimes end the borrow).
let first = &v[0];
println!("{first}");
v.push(4);
```

### Lookup-then-insert on a map
```rust
use std::collections::HashMap;

fn get_or_compute(cache: &mut HashMap<u64, String>, key: u64) -> &String {
    // The entry API performs one lookup and returns a reference tied to `cache`.
    cache.entry(key).or_insert_with(|| expensive(key))
}

fn expensive(key: u64) -> String {
    format!("value-{key}")
}
```

### Borrowing two fields of `self` mutably
```rust
struct Engine {
    queue: Vec<u32>,
    stats: Stats,
}
struct Stats {
    processed: u64,
}

impl Engine {
    fn drain(&mut self) {
        // Destructure to borrow disjoint fields independently; calling a `&mut self`
        // method inside the loop would conflict with the borrow of `self.queue`.
        let Engine { queue, stats } = self;
        for item in queue.drain(..) {
            stats.processed += u64::from(item > 0);
        }
    }
}
```

### Mutating elements while iterating
```rust
// Iterate mutably instead of indexing and re-borrowing.
for price in prices.iter_mut() {
    *price = (*price * 110) / 100;
}

// Removing while iterating: use retain.
orders.retain(|o| !o.cancelled);
```

### Returning references to local data (E0106 / E0515)
```rust
// Does not compile: returns a reference to a String dropped at the end of the function.
// fn greeting(name: &str) -> &str { &format!("hello {name}") }

fn greeting(name: &str) -> String {
    format!("hello {name}")
}
```

### Moving out of a borrowed value (E0507)
```rust
struct Job {
    name: String,
    payload: Option<Vec<u8>>,
}

fn take_payload(job: &mut Job) -> Option<Vec<u8>> {
    // `job.payload` cannot be moved out of `&mut Job`; `take` swaps in None.
    job.payload.take()
}

fn take_name(job: &mut Job) -> String {
    std::mem::take(&mut job.name) // leaves String::default() behind
}
```

### Closures capturing too much
```rust
// `move` closures for threads/tasks take ownership; clone an Arc before moving it.
let config = std::sync::Arc::new(load_config());
let worker_config = std::sync::Arc::clone(&config);
let handle = std::thread::spawn(move || run(&worker_config));
```

## 2. Lifetimes

```rust
// The output borrows from one of the inputs; both must outlive the result.
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

// A parser that borrows its input avoids copying tokens.
struct Tokens<'src> {
    rest: &'src str,
}

impl<'src> Iterator for Tokens<'src> {
    type Item = &'src str;
    fn next(&mut self) -> Option<Self::Item> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (token, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(token)
    }
}
```

Guidelines:
- Borrowing structs suit short-lived views (parsers, iterators). Long-lived application state should own its data.
- `'static` bound on a generic (`T: 'static`) means "contains no non-static borrows", not "lives forever"; owned types like `String` satisfy it.
- If lifetimes become tangled, consider owning (`String`), shared ownership (`Arc<str>`), or storing indices into an arena.

## 3. Avoiding needless allocation

```rust
use std::borrow::Cow;

// Allocates only when a change is needed.
fn normalize_tabs(input: &str) -> Cow<'_, str> {
    if input.contains('\t') {
        Cow::Owned(input.replace('\t', "    "))
    } else {
        Cow::Borrowed(input)
    }
}
```

| Pattern | Prefer |
|---|---|
| Parameter only read | `&str`, `&[T]`, `&Path`, `impl AsRef<Path>` |
| Parameter stored | Take `String`/`Vec<T>` by value (caller decides whether to clone) or `impl Into<String>` |
| Known final size | `Vec::with_capacity(n)` / `String::with_capacity(n)` (bound `n` if untrusted) |
| Building strings in a loop | `write!(s, ...)` via `std::fmt::Write`, or `push_str`, not repeated `format!` concatenation |
| Shared immutable data across threads | `Arc<T>`; clone the `Arc`, not the data |
| Large data passed through layers | Move it; cloning a `Vec` copies every element |

`clone()` on `Arc`/`Rc` is a reference-count increment; on `String`/`Vec`/`HashMap` it is a deep copy. Make the intent visible with `Arc::clone(&x)`.

## 4. Iterator idioms

```rust
// Sum of valid amounts, skipping parse failures explicitly.
let total: u64 = lines
    .iter()
    .filter_map(|l| l.parse::<u64>().ok())
    .sum();

// Collect into Result: stops at the first error.
let parsed: Result<Vec<u64>, _> = lines.iter().map(|l| l.parse::<u64>()).collect();

// Group without intermediate Vecs.
let mut by_status: HashMap<Status, Vec<&Order>> = HashMap::new();
for order in &orders {
    by_status.entry(order.status).or_default().push(order);
}
```
Keep chains lazy until a concrete collection is needed; do not `collect()` only to iterate again. Prefer `iter().any(...)`, `position`, `find` over manual flags.

## 5. Error type patterns

Library (typed, matchable, wraps sources without losing them):
```rust
use thiserror::Error;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum StoreError {
    #[error("record {id} not found")]
    NotFound { id: u64 },
    #[error("storage I/O failed")]
    Io(#[from] std::io::Error),
    #[error("corrupt record {id}")]
    Corrupt { id: u64, #[source] source: serde_json::Error },
}
```

Without a derive crate:
```rust
use std::fmt;

#[derive(Debug)]
pub enum ParseError {
    Empty,
    BadNumber(std::num::ParseIntError),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "input is empty"),
            ParseError::BadNumber(_) => write!(f, "input is not a number"),
        }
    }
}

impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ParseError::BadNumber(e) => Some(e),
            ParseError::Empty => None,
        }
    }
}

impl From<std::num::ParseIntError> for ParseError {
    fn from(e: std::num::ParseIntError) -> Self {
        ParseError::BadNumber(e)
    }
}
```

Rules:
- Display messages are lowercase fragments without trailing punctuation and do not repeat the source's message (reporters print the chain).
- Either wrap a source *or* include its text in your message, not both.
- Binaries: `fn main() -> anyhow::Result<()>` (or `Result<(), Box<dyn std::error::Error>>`) and print the full chain (`{:#}` with anyhow).
- Do not use `String` as an error type in libraries; callers cannot match on it.
- Map errors at layer boundaries (storage error -> domain error -> HTTP status) instead of leaking low-level types upward.

## 6. Trait and API design checklist (libraries)

- Public types implement `Debug`; implement `Clone`, `PartialEq`, `Eq`, `Hash`, `Default`, `Display` where they make semantic sense.
- Use standard conversion traits (`From`, `TryFrom`, `AsRef`) rather than ad hoc `to_x` functions where the conversion is natural.
- Keep struct fields private; provide constructors that validate, or builders for many optional fields.
- Use `#[non_exhaustive]` on public enums and structs that may grow.
- Seal traits that downstream crates should not implement (private supertrait in a private module).
- Prefer specific types over `bool` parameters (`enum Overwrite { Yes, No }`).
- Document errors (`# Errors`), panics (`# Panics`) and safety (`# Safety`) sections in rustdoc; examples use `?`, not `unwrap()`.
- Avoid exposing dependency types in the public API unless you accept coupling your semver to theirs.
