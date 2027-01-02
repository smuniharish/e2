# Julia packages, environments and reproducibility

Freshness: checked against Pkg documentation (v1), the Julia manual and JET/PrecompileTools/JuliaFormatter project documentation on 2027-01-02. Pkg features such as `[sources]` and workspaces depend on the Julia version; check `[compat] julia` before using them.

## 1. Environments

- Every project or analysis gets its own environment: `julia --project=.` (or `Pkg.activate(".")`).
- `Project.toml` lists direct dependencies and `[compat]`; `Manifest.toml` pins the whole resolved graph including versions and tree hashes.
- Environment stacking: the default `LOAD_PATH` includes the active project, the shared `@v1.x` environment and the stdlib. Tools installed in `@v1.x` (Revise, BenchmarkTools) are loadable from any project but are not recorded in it; a script that works interactively may fail in CI for this reason.
- Shared named environments (`Pkg.activate("tools"; shared=true)`, or `--project=@tools`) keep developer tools out of package projects.

### Manifest policy
| Project kind | Manifest |
|---|---|
| Application, service, analysis, paper | Commit `Manifest.toml`; CI runs `Pkg.instantiate()` not `Pkg.update()` |
| Reusable package | Usually not committed; CI resolves against `[compat]` to catch breakage; optionally keep a manifest for docs builds |

Manifests record the Julia version that produced them; recreate them when moving to a new minor Julia version (`Pkg.resolve()` or `Pkg.update()` deliberately, then review the diff).

## 2. Compat bounds

```toml
[compat]
julia = "1.10"            # supports 1.10 (LTS) up to, not including, 2.0
DataFrames = "1.6"        # ^1.6: >= 1.6.0, < 2.0.0
StaticArrays = "1.5, 1.9" # union of ranges
```
- Caret semantics by default: for `0.x` versions the minor number is treated as breaking (`"0.3"` means `>= 0.3.0, < 0.4.0`).
- Registration in the General registry requires compat entries for all dependencies; keep them for unregistered packages too.
- CompatHelper opens PRs when new major versions appear; review changelogs before widening bounds.
- Test the lower bounds occasionally (a downgrade CI job) so declared minima are real.

## 3. Test-only deps, workspaces, sources and extensions

- Legacy: `[extras]` plus `[targets] test = ["Test", ...]` in the package `Project.toml`.
- `test/Project.toml` as a separate environment is also supported.
- Workspaces: a `[workspace]` section with `projects = ["test", "docs", "benchmark"]` lets sub-projects share one manifest. Workspaces require Julia 1.12+, and Pkg documentation recommends them over the legacy `[extras]` approach for Julia 1.13 and later; packages that still support the 1.10 LTS keep `[extras]`/`[targets]` or a `test/Project.toml`.
- `[sources]` (Julia 1.11+) points a dependency at a URL, revision or local path (for example an unregistered sibling package in a monorepo). `[sources]` applies only when that project is the active project or workspace, not when the package is installed from a registry as someone else's dependency (packages added by URL or path have their sources collected recursively); do not rely on it for published packages.
- Package extensions: `[weakdeps]` plus `[extensions]` load glue code only when an optional dependency is also loaded (for example plotting recipes or GPU methods), keeping load time low.

```toml
[weakdeps]
CUDA = "052768ef-5323-5732-b1bb-66c8b64840ba"

[extensions]
MyPkgCUDAExt = "CUDA"
```
The extension module lives in `ext/MyPkgCUDAExt.jl`. Let `Pkg.add` write UUIDs; do not copy them by hand.

## 4. Precompilation and time-to-first-X

- Packages precompile on install or first load; Julia caches native code in package images, so well-precompiled packages have low first-call latency.
- Add a representative workload with PrecompileTools:
```julia
module HeatSim
using PrecompileTools
# ... definitions ...
@setup_workload begin
    g = Grid(rand(64), 0.1); out = similar(g.u)
    @compile_workload begin
        step!(out, g, 1e-3)
    end
end
end
```
- Invalidations (new methods that make compiled code stale) erase precompile benefits. Avoid piracy and overly broad methods on Base functions (for example `Base.convert(::Type{Any}, ...)`); analyse with SnoopCompile.
- `@time_imports using MyPkg` reports load time per dependency; drop heavy dependencies or move them to extensions.
- PackageCompiler: `create_sysimage(["MyPkg"]; sysimage_path="my.so", precompile_execution_file="warmup.jl")` for fast-starting REPLs or jobs; `create_app` builds a relocatable application directory with an executable. Sysimages bake in package versions; rebuild them whenever the manifest changes.

## 5. Tests

```julia
# test/runtests.jl
using HeatSim, Test

@testset "HeatSim" begin
    @testset "conservation" begin
        g = Grid(ones(100), 0.1); out = similar(g.u)
        step!(out, g, 1e-4)
        @test isapprox(sum(out), sum(g.u); rtol = 1e-12)
    end
    @testset "errors" begin
        @test_throws DimensionMismatch step!(zeros(3), Grid(ones(4), 0.1), 1e-4)
    end
    @testset "inference" begin
        g = Grid(ones(10), 0.1)
        @inferred step!(similar(g.u), g, 1e-4)
    end
end
```
- `isapprox` (operator form `\approx`) defaults to a relative tolerance of `sqrt(eps)` and no absolute tolerance; comparisons with zero need `atol`. Choose and justify tolerances from the numerical analysis, not by loosening until tests pass.
- `@test_broken` records known failures; `@testset` with `for` loops parameterises cases.
- Property-style tests: Supposition.jl or hand-rolled randomised tests with an explicit seeded RNG.
- Aqua (`Aqua.test_all(HeatSim)`) checks ambiguities, unbound type parameters, undefined exports, stale dependencies, compat entries and type piracy.
- JET: `JET.test_package(HeatSim)` or `report_package` in a CI job; `@test_opt` and `@test_call` assert optimisation and error-freedom for specific calls.

## 6. Formatting and CI

- JuliaFormatter: `using JuliaFormatter; format(".")`; configure with a committed `.JuliaFormatter.toml` (for example `style = "blue"`). In CI, run `format(".")` and fail if `git diff --exit-code` shows changes. The project's documentation site was unavailable on 2027-01-02; use the GitHub repository README for options.
- A typical GitHub Actions matrix uses `julia-actions/setup-julia` with versions `lts` and `1` (latest release), plus `pre` optionally; `julia-actions/cache`, `julia-buildpkg`, `julia-runtest` and coverage upload.
- Run the LTS job to keep the `[compat] julia` floor honest.

## 7. Numerical correctness

Delegate accuracy, stability and tolerance analysis to `numerical-methods`; Julia-specific behaviour:
- `Int` is 64-bit on 64-bit platforms and wraps on overflow without error. Use `Base.checked_mul` etc., `widemul`, `Int128` or `BigInt` where overflow is possible.
- `0.1 + 0.2 == 0.3` is `false`; compare with `isapprox` and a reasoned tolerance.
- `BigFloat` precision is set with `setprecision(BigFloat, 256) do ... end`; literals like `BigFloat(0.1)` inherit the `Float64` rounding error; use `big"0.1"` or `parse(BigFloat, "0.1")`.
- `Float16` and `Float32` accumulate error faster; accumulate in wider types (`sum(Float64, xs)`) when needed.
- `@fastmath` permits reassociation and ignores NaN/Inf semantics; do not use it in code whose correctness depends on IEEE behaviour.
- Rigorous bounds: IntervalArithmetic.jl provides interval types; whether interval enclosure is the right verification method is a `numerical-methods` decision.
- `NaN` propagates silently; check outputs with `all(isfinite, result)` at stage boundaries.

## 8. Reproducible results

- Use explicit RNG objects: `rng = Xoshiro(20270102)` passed to `rand(rng, ...)`, not the global RNG. Record the seed.
- Random streams are not guaranteed identical across Julia minor versions; pin the Julia version (juliaup channel or container) when bitwise reproduction is required, and record `versioninfo()`.
- Record thread count, BLAS library and thread count (`BLAS.get_config()`, `BLAS.get_num_threads()`), CPU model and GPU/driver in results metadata.
- Commit the manifest; archive it with published results; for long-term reproduction use a container image with the Julia binary and a populated depot, following `release-engineering` build-reproducibility practices.
- Parallel reductions and GPU atomics can change floating-point results between runs; document which outputs are bitwise reproducible and which are reproducible within tolerance.

## 9. Upgrade checklist

1. Read NEWS for each minor version crossed (for example 1.13 changed `hash` values for `AbstractString` and the return value of `@doc`).
2. Update `[compat] julia` only after the test matrix passes.
3. Re-run `@code_warntype`/JET on hot paths and BenchmarkTools suites; inference can improve or regress.
4. Rebuild sysimages and recreate manifests.
