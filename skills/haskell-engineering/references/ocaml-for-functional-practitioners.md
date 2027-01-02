# OCaml for typed functional practitioners

Freshness: checked against the OCaml manual (5.5: effect handlers, parallelism, memory model, ThreadSanitizer chapters) on 2027-01-02. Effect-handler syntax, domain APIs and runtime features are version-specific; confirm against the manual for the compiler in the opam switch.

This reference covers OCaml for engineers who know Haskell or another typed functional language. It focuses on where OCaml differs and what that changes in review, testing and operations.

## 1. Evaluation and purity differences

| Topic | Haskell | OCaml |
|---|---|---|
| Evaluation | Non-strict; thunks by default | Strict (call-by-value); laziness only via `lazy e` / `Lazy.force` and `Seq.t` |
| Effects | Tracked in types (`IO`) | Untracked; any function may mutate (`ref`, arrays, `Hashtbl`) or perform I/O |
| Space leaks | Thunk build-up is the classic leak | Rare from laziness; leaks come from retained references (global tables, closures, caches) |
| Type classes | Yes | No; modules, functors and first-class modules provide ad hoc polymorphism |
| Errors | `Maybe`/`Either`, exceptions in `IO` | `option`/`result` plus cheap, widely used exceptions |
| Strings | `String` is a list; use `Text` | `string` is immutable bytes; UTF-8 is a convention, validated with `String.is_valid_utf_8` and decoded with `String.get_utf_8_uchar` |

Consequences for review:
- In OCaml, evaluation order of function arguments is unspecified (in practice often right to left); do not rely on side effects in arguments. Bind with `let` to sequence.
- `Seq.t` is lazy and re-evaluates on each traversal unless memoised (`Seq.memoize`); effectful sequences may repeat effects.
- Because effects are untracked, purity is a discipline: keep mutable state inside modules with abstract types and narrow interfaces (`.mli` files).

## 2. Types, modules and interfaces

- Every public module should have an `.mli` that hides representation (`type t`) and exposes constructors and accessors, the OCaml equivalent of a Haskell export list with smart constructors.
- Functors (`module Make (K : Map.OrderedType) = ...`) replace many uses of Haskell type classes; first-class modules enable runtime selection.
- Polymorphic variants and GADTs exist; use them for the same reasons as in Haskell and with the same caution about error-message complexity.
- **Polymorphic comparison** (`=`, `compare`, `<`, `Hashtbl.hash`) works structurally on any type: it raises on functional values, can loop on cyclic values, ignores abstraction (two representations of the same set compare unequal) and is slower than specialised functions. Use `Int.equal`, `String.compare`, or a module's own `equal`/`compare`. Base/Core shadow polymorphic comparison by default for this reason.
- `==` is physical equality; confusing it with structural `=` is a common bug.

## 3. Exceptions versus result types

| Situation | Prefer |
|---|---|
| Expected absence in a lookup | `_opt` functions (`List.find_opt`, `Hashtbl.find_opt`) returning `option` |
| Recoverable domain failure that callers must handle | `('a, error) result` with a variant `error` type; compose with `Result.bind` or `let*` binding operators |
| Programming error, broken invariant | `invalid_arg`, `failwith` or `assert` |
| Cleanup on every path | `Fun.protect ~finally:(fun () -> close ic) (fun () -> ...)` |
| Deep early exit inside a local algorithm | A local exception caught in the same function |

```ocaml
type error = Not_found_id of string | Invalid_qty of int

let ( let* ) = Result.bind

let place_order store ~id ~qty =
  let* item = Option.to_result ~none:(Not_found_id id) (Store.find_opt store id) in
  let* () = if qty > 0 then Ok () else Error (Invalid_qty qty) in
  Ok (Store.reserve store item qty)
```
- Exceptions are not in OCaml function types; document `@raise` in the `.mli` and catch narrowly. Catch-all `with _ ->` also catches `Out_of_memory` and `Stack_overflow`; avoid it outside top-level handlers.
- Functions that raise `Not_found` (`List.find`, `Hashtbl.find`) are the OCaml analogue of Haskell partial functions at trust boundaries.

## 4. OCaml 5 parallelism and effects

### Domains
OCaml 5.0 introduced shared-memory parallelism through domains. `Domain.spawn f` runs `f` in parallel and `Domain.join d` waits for its result. Domains are heavyweight (each has its own minor heap and runtime state); do not spawn one per task. Use a pool (for example Domainslib's task pool, or an Eio executor pool) sized with `Domain.recommended_domain_count ()`.

```ocaml
let parallel_sum arr =
  let n = Array.length arr in
  let half = n / 2 in
  let sum lo hi = let s = ref 0 in for i = lo to hi - 1 do s := !s + arr.(i) done; !s in
  let d = Domain.spawn (fun () -> sum 0 half) in
  let right = sum half n in
  Domain.join d + right
```
- Shared mutable state between domains needs `Atomic.t`, `Mutex` (with `Mutex.protect`), `Condition` or `Semaphore`. The OCaml memory model guarantees memory safety even for racy programs (they may observe non-sequentially-consistent results but do not crash); data-race-free programs have sequentially consistent behaviour.
- Racy code is still wrong. Build a ThreadSanitizer-enabled compiler switch (see the manual's ThreadSanitizer chapter for the configure option and supported platforms) and run tests under it to detect data races.
- Global mutable state from OCaml 4 code (`Hashtbl` caches, `Random` default state, `Format.std_formatter` buffers) becomes shared between domains; audit it before enabling parallelism.
- C stubs must follow the OCaml 5 runtime rules (register roots, release the runtime lock around blocking calls); review them as native code.

### Effect handlers
Effect handlers were introduced in OCaml 5.0; dedicated syntax for deep handlers (`match ... with effect E v, k -> ...`) arrived in OCaml 5.3. Earlier 5.x code uses `Effect.Deep.try_with` and `match_with` with handler records.

```ocaml
open Effect
open Effect.Deep

type _ Effect.t += Ask : string Effect.t

let greet () = "hello, " ^ perform Ask

let () =
  let r = match greet () with
    | v -> v
    | effect Ask, k -> continue k "world"   (* OCaml 5.3+ syntax *)
  in
  print_endline r
```
- Continuations are one-shot: resuming `k` twice raises `Continuation_already_resumed`. Performing an effect with no enclosing handler raises `Effect.Unhandled`.
- Effects are untyped in OCaml 5 signatures: nothing in a function's type says it performs `Ask`. Document effects in `.mli` files and handle them at a clear boundary.
- Application code normally uses effects through libraries (Eio for direct-style concurrent I/O) rather than defining its own scheduler.

## 5. opam and dune

```text
opam switch create . 5.5.0 --no-install      # project-local switch in ./_opam
opam install . --deps-only --with-test --with-doc
dune build
dune runtest
dune build @fmt --auto-promote               # apply ocamlformat
```
- Declare dependencies in `dune-project` (with `(generate_opam_files true)`) or directly in `*.opam`; give version constraints (`"cmdliner" {>= "1.3.0"}`).
- For reproducible CI, pin the opam repository commit or use a lock mechanism supported by your opam or dune version, and cache the switch keyed on the lock data.
- `dune` profiles: the default `dev` profile turns many warnings into errors; `--profile release` relaxes them. Make CI build in `dev` (or set explicit `:standard` flags) so warnings fail the build.
- Useful warning stance: keep 8 (non-exhaustive match), 9 (missing record fields in pattern), 26/27/32-39 (unused values) enabled; do not disable warning 8 to silence a match.

### ocamlformat
Commit `.ocamlformat` with an explicit `version=` so everyone uses the same formatter release; `dune build @fmt` fails when files differ.

## 6. Testing

- **Alcotest**: readable unit tests grouped into suites.
```ocaml
let test_qty () =
  Alcotest.(check bool) "rejects zero" true (Result.is_error (Qty.make 0))

let () = Alcotest.run "orders" [ "qty", [ Alcotest.test_case "zero" `Quick test_qty ] ]
```
- **QCheck** (with `qcheck-alcotest` to run inside Alcotest): property tests with generators and shrinking, the analogue of QuickCheck. Use the same property shapes as Haskell: round-trips, invariants, model equivalence. QCheck also has state-machine testing (`qcheck-stm`) and a parallel linearisability tester (`qcheck-lin`) useful for OCaml 5 data structures.
- **ppx_expect / dune cram tests**: snapshot tests whose expected output is promoted with `dune promote` after review.
- Coverage with `bisect_ppx`; fuzzing with `crowbar` or afl instrumentation (see the manual's afl-fuzz chapter).

## 7. Security and reliability

- `Obj.magic` defeats the type system; treat any use as unsafe code requiring review.
- `Marshal` on untrusted input is unsafe (it can produce ill-typed values and crash the runtime); use a schema-based format (JSON with validation, protobuf, sexp with typed conversion).
- `Array.unsafe_get`, `Bytes.unsafe_to_string` and `-unsafe` compilation remove bounds checks or immutability guarantees.
- `Unix.system` runs a shell; prefer `Unix.create_process` with an argument array.
- Stack depth: deep non-tail recursion on large inputs can still raise `Stack_overflow` when the runtime stack limit is reached. Prefer tail recursion or `List` functions documented as tail-recursive.
- Check the compiler and dependencies against the OCaml security page (ocaml.org/security) and the `ocaml/security-advisories` repository as part of release.
