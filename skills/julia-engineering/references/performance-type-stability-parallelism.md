# Julia performance, type stability and parallelism

Freshness: checked against the Julia manual (performance tips, multi-threading), BenchmarkTools and JET documentation on 2027-01-02 (Julia 1.13.6 current, 1.10.14 LTS). Compiler inference and allocation behaviour change between versions; re-measure after upgrades.

## 1. Diagnosis order

1. Reproduce with a realistic workload inside a function (never benchmark top-level code).
2. `@time f(x)` twice: the first call includes compilation; the second shows steady-state time, allocations and GC percentage.
3. If allocations are unexpected, check inference with `@code_warntype f(x)`.
4. For larger call graphs, `using JET; @report_opt f(x)` lists every runtime dispatch and the call chain leading to it.
5. Profile CPU (`Profile`) and allocations (`Profile.Allocs`) only after inference problems are fixed; instability dominates most other costs.
6. Benchmark candidate fixes with BenchmarkTools and keep the before/after output with the change.

## 2. Reading `@code_warntype`

```julia
function mean_pos(xs)
    s = 0            # Int
    n = 0
    for x in xs
        x > 0 || continue
        s += x       # becomes Float64 if xs is Vector{Float64}
        n += 1
    end
    return s / n
end
@code_warntype mean_pos(rand(100))
```
- The `Locals` section shows `s::Union{Float64, Int64}`; small unions are handled by union splitting but add branches. Fix by initialising with `zero(eltype(xs))`.
- `Body::Any` or `::Any` on a call means runtime dispatch and usually boxing allocations.
- `Core.Box` means a captured variable is reassigned inside a closure. Rewrite so captured variables are assigned once, or wrap in `let x = x ... end`.

### Common instability sources and fixes
| Source | Fix |
|---|---|
| Untyped global `data = rand(10)` used in a function | Pass as argument; or `const data = ...`; or typed global `data::Vector{Float64} = ...` (1.8+) |
| Abstract field `struct S; x::Real; end` | Parametric `struct S{T<:Real}; x::T; end` |
| Container with abstract element type `Vector{Real}` | `Vector{Float64}` or parametric element type |
| Return type depends on a value (`x > 0 ? 1 : 1.0`) | Return one type (`x > 0 ? 1.0 : 1.0`), or use `oftype` |
| Type chosen from runtime data (`Val(n)` from input, parsed types) | Function barrier: compute the type-unstable value, then call a kernel function that specialises on it |
| Keyword arguments with changing types in hot loops | Pass positionally to an inner method |
| `Dict{String,Any}` configuration reaching a kernel | Convert to a concrete struct at the boundary |

Function barrier:
```julia
function run(config::Dict{String,Any})
    T = config["precision"] == "single" ? Float32 : Float64
    u = zeros(T, config["n"]::Int)
    return kernel!(u)            # kernel! specialises on Vector{T}
end
```

## 3. Allocation hunting

- `@allocated f(x)` after warm-up gives bytes for one call; assert zero in tests for kernels that must not allocate.
- `julia --track-allocation=user script.jl` writes `.mem` files per source file; run the workload twice and call `Profile.clear_malloc_data()` after the first run so compilation allocations are excluded.
- `Profile.Allocs.@profile sample_rate=0.1 f(x)` samples allocations with types and stack traces; visualise with PProf.jl.

Typical fixes:
- Slices copy: `a[:, j]` allocates; use `@views` or `view(a, :, j)`.
- Non-fused broadcasting: `y = a .* x .+ b` allocates `y`; write `y .= a .* x .+ b` or `@. y = a * x + b` into a preallocated array.
- Arrays are column-major: loop with the first index innermost.
- Small fixed-size vectors (3D points): StaticArrays `SVector` avoids heap allocation.
- Reuse buffers across iterations; provide `f!(out, args...)` alongside allocating `f(args...)`.

## 4. BenchmarkTools procedure

```julia
using BenchmarkTools
x = rand(10_000)
b_old = @benchmark old_sum($x)
b_new = @benchmark new_sum($x)
judge(median(b_new), median(b_old))       # improvement / regression / invariant
```
- Interpolate globals with `$` so the benchmark measures the function, not global access.
- Use `setup=(x = rand(1000)) evals=1` when the function mutates its input, so each sample starts fresh.
- `@btime` prints the minimum time and allocations; `@benchmark` gives the distribution. Report median and minimum, allocations, Julia version, thread count and CPU.
- For suites tracked over time use `BenchmarkGroup`, `tune!`, save results with `BenchmarkTools.save`, and compare in CI with a noise threshold (for example via PkgBenchmark or AirspeedVelocity).

## 5. CPU profiling

```julia
using Profile
workload()                           # compile first
Profile.clear()
@profile for _ in 1:100; workload(); end
Profile.print(format = :flat, sortedby = :count, mincount = 50)
```
Flame graphs: ProfileView.jl (`@profview`) or PProf.jl. In VS Code, `@profview` opens the built-in viewer. Look for time in `jl_apply_generic` (dynamic dispatch) and GC, which point back to instability and allocation.

## 6. Threads and tasks

- Since Julia 1.12, Julia starts by default with one default thread and one interactive thread (earlier versions, including the 1.10 LTS, start with no interactive thread); set `julia -t auto` or `-t 8,1` (default,interactive). The `-t/--threads` option takes precedence over `JULIA_NUM_THREADS`.
- `Threads.@spawn` creates tasks that may run on and migrate between threads; `fetch` collects results.
- Do not index per-thread buffers with `Threads.threadid()`: tasks can migrate after yielding, so two tasks may share a buffer. Use per-task state:

```julia
function psum(f, xs; ntasks = Threads.nthreads())
    chunks = Iterators.partition(xs, cld(length(xs), ntasks))
    tasks = map(chunks) do c
        Threads.@spawn sum(f, c; init = zero(eltype(xs)))
    end
    return sum(fetch, tasks)      # fixed chunking and order: deterministic result
end
```
- Shared mutable state needs `Threads.Atomic`, `@atomic` fields, `ReentrantLock` (with `lock(l) do ... end`) or channels.
- Floating-point reductions depend on association order: dynamic scheduling can change results in the last bits. Use fixed chunking when bitwise reproducibility matters, and compare with tolerance otherwise.
- BLAS has its own thread pool; combining Julia threads with multithreaded BLAS oversubscribes cores. Set `LinearAlgebra.BLAS.set_num_threads(1)` inside threaded regions that call BLAS.
- GC pauses stop all threads; allocation-heavy threaded code scales poorly. Fix allocations first.

## 7. Distributed

```julia
using Distributed
addprocs(4; exeflags = "--project=$(Base.active_project())")
@everywhere using MySim
results = pmap(run_case, cases)   # each case is independent and expensive
```
- Workers are separate processes with separate memory; data crosses via serialisation. Send small inputs and compute large data on the worker.
- Ensure workers use the same project and manifest (`--project`), and load code with `@everywhere`.
- Use cluster managers (ClusterManagers.jl, SlurmClusterManager.jl) for schedulers; configuration belongs with the HPC operators.

## 8. GPU with CUDA.jl (high level)

- `using CUDA; CUDA.functional()` checks driver and device; CUDA.jl downloads a compatible toolkit as artifacts.
- Move data once: `d = CuArray(x)`; operate with broadcasting and array functions (`d .= d .* 2f0`, `sum(d)`, `A * B` via CUBLAS); copy back with `Array(d)`.
- Keep scalar indexing disallowed (the default in non-interactive code): element-by-element access from the host is extremely slow.
- Prefer `Float32` unless accuracy analysis requires `Float64`; many GPUs have far lower `Float64` throughput.
- Time GPU code with `CUDA.@sync` or `CUDA.@time` because kernel launches are asynchronous.
- Vendor-neutral code can use KernelAbstractions.jl; AMDGPU.jl and Metal.jl provide similar array types.

## 9. Worked diagnoses

**Simulation allocates 2 GB per run.** `@code_warntype step!(state)` shows `state.params::Any` because `struct State; params; end` has an untyped field. Parametrise the struct; allocations fall to the preallocated arrays only; BenchmarkTools shows the before/after.

**Threaded histogram gives wrong counts.** Each iteration does `counts[bin] += 1` on a shared array. Use per-task histograms merged at the end (as in `psum`), or atomics for low contention. Add a test comparing with the serial version.

**Results differ in the last digit between `-t 1` and `-t 8`.** Reduction order changes with the number of chunks. Either fix `ntasks` independently of thread count, or accept differences within a tolerance justified by `numerical-methods` and document it.
