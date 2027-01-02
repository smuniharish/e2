# Laziness, concurrency and profiling

Freshness: checked against the GHC User's Guide for GHC 9.14 (profiling, RTS options, language editions) on 2027-01-02. Flags and defaults change between GHC releases; confirm against the guide for the compiler in use.

## 1. Evaluation model in practice

Haskell evaluates an expression only when its value is demanded by a pattern match, a strict primitive or the runtime (printing, `IO` sequencing). Until then the expression is a heap-allocated thunk that holds references to everything it needs.

- **WHNF**: evaluated to the outermost constructor or lambda. `seq a b` forces `a` to WHNF before returning `b`. For a pair, WHNF is `(_, _)` with both components still thunks; for a list, it is `_ : _` or `[]`.
- **Normal form**: fully evaluated. `Control.DeepSeq.deepseq`, `force` and `rnf` need an `NFData` instance (derive via `Generic` with `deriving anyclass (NFData)`).
- **Bang patterns** (`BangPatterns`, in GHC2021 and GHC2024): `go !acc (x:xs) = go (acc + x) xs` forces `acc` to WHNF on each call.
- **Strict fields**: `data P = P !Int !Int` forces fields when the constructor is evaluated. `StrictData` makes every field in the module strict unless marked `~`. `Strict` also makes bindings strict and is rarely appropriate module-wide.
- **`evaluate`** (`Control.Exception`) forces to WHNF in `IO` at a known point, so exceptions from evaluation are raised inside the surrounding handler. `return $! x` is similar inside a monad.

### Classic leak shapes
| Code | Problem | Fix |
|---|---|---|
| `foldl (+) 0 xs` | Builds `((0+x1)+x2)+...` before evaluating | `foldl'` from `Data.List` |
| `Map.insertWith (+) k 1 m` on `Data.Map.Lazy` | Values become `1+1+1+...` thunks | `Data.Map.Strict` |
| `modifyIORef ref (+1)` in a loop | IORef holds a growing thunk | `modifyIORef'` or `atomicModifyIORef'` |
| `data Stats = Stats { count :: Int, total :: Double }` updated per event | Record fields accumulate thunks | Strict fields or `StrictData` |
| `mean xs = sum xs / fromIntegral (length xs)` on a large list | List is retained between the two traversals | Single strict fold computing both |
| `lines <$> readFile path` processed lazily while the file is mutated | Lazy I/O: read timing and handle closing are unpredictable | Strict `Data.Text.IO.readFile` or a streaming library |
| `State` monad counter with lazy `modify` | Thunk chain in the state | `modify'` and `Control.Monad.State.Strict` |

Over-strictness is also a bug: forcing an infinite structure diverges, and making every field strict can evaluate expensive values that are never used. Apply strictness to accumulators and long-lived state, not indiscriminately.

## 2. Space-leak diagnosis procedure

1. **Confirm the symptom** with `+RTS -s` (link with `-rtsopts`, or bake options in with `-with-rtsopts`). Compare "maximum residency" and "% GC time" for inputs of size N and 2N. Residency that doubles with input for a streaming computation indicates retention.
2. **Heap profile by closure type** without a profiling build: `./app +RTS -hT -i0.5 -RTS`, which writes `app.hp`. Render with `hp2ps -c app.hp` or load into eventlog2html if the profile went to the eventlog (`-hT -l`). A growing `THUNK`, `(:)` or `Map` band identifies the kind of retained data.
3. **Map closures to source** with info-table profiling: compile with `-finfo-table-map` (optionally `-fdistinct-constructor-tables`) and run with `+RTS -hi`. Each band then corresponds to an info table whose source location can be resolved, still without the profiling runtime.
4. **Cost-centre profiles** when you need who allocated it: `cabal build --enable-profiling --ghc-options=-fprof-late`, then `+RTS -hc` (by cost centre), `-hy` (by type) or `-hr` (retainer). `-fprof-late` (since GHC 9.4.1) adds cost centres after optimisation, so profiles better reflect optimised code.
5. **Fix** the narrowest cause: strict accumulator, strict container, dropping a reference (for example, not keeping the whole input list alive through a closure).
6. **Re-measure** with the same input sizes and record residency before and after.

Worked example: a log aggregator's resident memory grew to 3 GB on a 1 GB input. `-hT` showed a dominant `THUNK` band; `-hi` mapped it to `Stats.hs:41`, a `Map.insertWith (+)` on `Data.Map.Lazy`. Switching the import to `Data.Map.Strict` and making `Stats` fields strict reduced maximum residency to under 100 MB and GC time from 60% to 8%.

## 3. Time profiling

```text
cabal build --enable-profiling --ghc-options="-fprof-late"
cabal run app --enable-profiling -- +RTS -p -RTS input.dat   # writes app.prof
```
Read `individual %time` and `%alloc` for hot cost centres and `inherited` for subtrees. Profiling changes optimisation; validate a fix with a non-profiled build and `+RTS -s` or a `tasty-bench`/`criterion` benchmark. Useful Core inspection: `-ddump-simpl -dsuppress-all -dsuppress-uniques -ddump-to-file` to check that a hot loop is unboxed (`Int#`) and specialised.

## 4. Exceptions and masking

- `throwIO` for exceptions in `IO`; `throw` in pure code raises when the value is evaluated, possibly outside the intended handler.
- Asynchronous exceptions can arrive at any allocation point. `bracket acquire release use` runs `acquire` and `release` with asynchronous exceptions masked, so a kill between acquire and the start of `use` cannot leak the resource.
- `mask_` long-running blocking code only with care: interruptible operations (`takeMVar`, most blocking I/O) can still receive exceptions while masked; `uninterruptibleMask_` can make a thread unkillable.
- `Control.Exception.catch` with `SomeException` catches `ThreadKilled`, `AsyncCancelled` and `Timeout`. The `safe-exceptions` and `unliftio` packages provide `catchAny`/`tryAny` that rethrow asynchronous exceptions, and their `bracket` variants use uninterruptible masking for cleanup.
- `error` and `undefined` produce `ErrorCall`; treat them as bugs, not control flow.

```haskell
import qualified UnliftIO.Exception as E
import Control.Exception (evaluate)
import Control.DeepSeq (force)

handleRequest :: Env -> Request -> IO Response
handleRequest env req = do
  r <- E.tryAny (evaluate . force =<< process env req) -- evaluate inside the handler
  case r of
    Right resp -> pure resp
    Left err   -> do logError env err; pure internalError
```

## 5. Concurrency patterns

### Structured concurrency with async
```haskell
import Control.Concurrent.Async (withAsync, concurrently, race, mapConcurrently)

main = withAsync metricsReporter $ \_ -> do   -- reporter cancelled when the block exits
  (users, orders) <- concurrently fetchUsers fetchOrders
  r <- race (threadDelay 2_000_000) slowCall  -- Left () on timeout, Right x otherwise
  ...
```
- `withAsync` guarantees the child is cancelled if the parent exits or throws; bare `forkIO` gives no such guarantee and silently drops the child's exceptions.
- `link` propagates a child's exception to the parent when a long-lived background thread must not fail silently.
- Bound fan-out over large inputs (for example with a `QSem` or a fixed worker pool over a `TBQueue`) instead of `mapConcurrently` over millions of items.

### STM
```haskell
transfer :: TVar Int -> TVar Int -> Int -> STM ()
transfer from to n = do
  bal <- readTVar from
  when (bal < n) retry            -- block until the balance changes
  modifyTVar' from (subtract n)
  modifyTVar' to (+ n)
```
- Transactions re-run on conflict; never perform `IO` inside (the type system prevents it unless `unsafeIOToSTM` is used).
- Large transactions touching many `TVar`s under contention can starve; keep them small, or shard state.
- `TBQueue` gives bounded queues with backpressure; `TQueue` is unbounded.

### RTS and threads
- Link with `-threaded` for parallelism (`+RTS -N` or `-N4`) and so that `safe` FFI calls do not block other Haskell threads.
- `forkOn`/`-qa` affinity settings are rarely needed; measure first.
- `+RTS -A64m` (larger allocation area) can reduce GC frequency for allocation-heavy parallel programs; validate with `-s`.
- Use `-xn` (non-moving collector) only after measuring pause times; it trades throughput for shorter pauses on large heaps.

### Eventlog
```text
ghc -threaded -rtsopts Main.hs   # check `./Main +RTS --info` for eventlog support; link with -eventlog if missing
./Main +RTS -N4 -l -RTS
```
Open `Main.eventlog` with ThreadScope or eventlog2html to see capability utilisation, GC pauses and thread migration. Add user markers with `Debug.Trace.traceMarkerIO` around phases.

## 6. Type-level features used responsibly

- Prefer plain ADTs and newtypes; reach for GADTs when constructors must refine types (typed expression trees, protocol states), for `DataKinds` when indexing by a finite set of states, and for type families when a type depends on another type.
- Each advanced feature increases error-message complexity and onboarding cost; record why it is needed in the module header.
- `UndecidableInstances`, `IncoherentInstances` and orphan instances need explicit review; `-Worphans` surfaces the latter.
- `deriving via` and `GeneralisedNewtypeDeriving` remove boilerplate safely when the representation really is shared.
- Keep type-class hierarchies shallow and lawful; test laws with QuickCheck (see the packaging reference).
