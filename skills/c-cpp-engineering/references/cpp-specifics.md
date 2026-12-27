# C++ specifics

Detail for `c-cpp-engineering` on C++ (C++17, C++20, C++23). Library feature support differs between libstdc++, libc++ and the MSVC STL; check feature-test macros (`__cpp_lib_expected`, `__cpp_lib_span`) and compiler status pages before relying on newer features. `__cplusplus` is 201703L for C++17 and 202002L for C++20 (MSVC reports it correctly only with `/Zc:__cplusplus`).

## Lifetimes and dangling
| Pattern | Problem | Fix |
|---|---|---|
| `std::string_view sv = make_string();` | Temporary destroyed at end of full expression | Store `std::string`; use views only for parameters and short-lived locals |
| `auto& x = v[0]; v.push_back(y); use(x);` | Reallocation invalidates references and iterators | Take index, or `reserve` first and document it |
| Lambda capturing `[&]` stored in a callback | Captured locals die before the callback runs | Capture by value or `shared_from_this`/`weak_ptr` for objects |
| Returning `const T&` to a member of a temporary | Reference to destroyed temporary | Return by value |
| `for (auto& e : get_obj().items())` (pre-C++23) | Temporary `get_obj()` destroyed before the loop body | Bind the object to a named variable first (C++23 extends temporaries in range-for initialisers) |
| `std::thread` capturing locals by reference, then function returns | Thread uses dead stack | Join before return; prefer `std::jthread` (C++20) |

ASan (`detect_stack_use_after_return=1`), `-Wdangling` family warnings (recent GCC/Clang), and clang-tidy `bugprone-dangling-handle` catch many of these.

## Special members and move semantics
- Rule of zero: compose RAII members (`std::unique_ptr`, containers, `std::string`) and declare no destructor or copy/move members.
- Rule of five: a class that directly owns a resource defines or `= delete`s destructor, copy constructor, copy assignment, move constructor and move assignment. Declaring a destructor or copy operation suppresses the implicit move operations, which silently turns moves into copies.
- Mark move constructor and move assignment `noexcept` when they cannot throw; `std::vector` uses `std::move_if_noexcept` during reallocation.
- Copy-and-swap gives strong exception safety for assignment at the cost of a copy; self-assignment must be safe either way.
- `std::move` on a `const` object yields a copy; returning a local by name should not use `std::move` (it inhibits NRVO, `-Wpessimizing-move`).
- After a move, only assign to or destroy the source unless the type documents a stronger post-condition.
- Single-argument constructors `explicit` unless implicit conversion is intended; `[[nodiscard]]` on functions returning error values or owning handles.

## Exceptions, `noexcept` and error types
- Exception safety guarantees: nothrow, strong (commit or roll back), basic (invariants hold, no leaks). Document which public operations provide which.
- Destructors are implicitly `noexcept`; an exception escaping one during unwinding calls `std::terminate`.
- Never throw across a C ABI (`extern "C"`), a plugin boundary, or out of a thread function; catch and translate to an error code or `std::exception_ptr`.
- `std::expected<T, E>` (C++23) and `std::optional<T>` (C++17) express expected failures without exceptions; `std::error_code` integrates with OS errors.
- Builds with `-fno-exceptions` must not call throwing standard library functions on failure paths they cannot handle; know which allocations would terminate.

## Memory model and atomics
- A data race (two unsynchronised accesses, at least one a write, to a non-atomic object) is UB; TSan detects races on executed paths.
- `std::atomic<T>` defaults to `memory_order_seq_cst`. Use `memory_order_release` on publish and `memory_order_acquire` on consume for message passing; `memory_order_relaxed` only for counters and statistics with no ordering dependency.
- `std::atomic<std::shared_ptr<T>>` (C++20) replaces the deprecated free-function `std::atomic_load` overloads for shared pointers.
- Locks: `std::mutex` with `std::lock_guard`/`std::unique_lock`; `std::scoped_lock` (C++17) locks several mutexes without deadlock; `std::shared_mutex` for read-mostly data after measuring.
- `std::condition_variable` waits use the predicate overload: `cv.wait(lock, [&]{ return ready; });`.
- `std::jthread` and `std::stop_token` (C++20) give joining and cooperative cancellation; `std::latch`, `std::barrier` and `std::counting_semaphore` are C++20.
- Lock-free structures need expert review, a written ordering argument and stress tests under TSan and on weakly ordered hardware (ARM).

## Standard levels (feature map)
| Feature | Level |
|---|---|
| `std::optional`, `std::variant`, `std::string_view`, `std::filesystem`, structured bindings, `if constexpr`, guaranteed copy elision, inline variables, parallel algorithms | C++17 |
| Concepts, ranges, `std::span`, `std::format`, coroutines (language), modules (language), three-way comparison `<=>`, `consteval`, designated initialisers, `std::jthread`, `std::atomic_ref` | C++20 |
| `std::expected`, `std::print`, `std::mdspan`, `std::flat_map`, deducing `this`, `if consteval`, `std::move_only_function`, `std::stacktrace`, `import std;` | C++23 |

Modules and `import std;` support varies across compilers and CMake versions; verify with the actual toolchain before adopting in shared code.

## CMake packaging
- Use targets and usage requirements (`target_link_libraries(app PRIVATE codec)`), not global `include_directories` or `CMAKE_CXX_FLAGS` edits.
- Set the standard with `target_compile_features(lib PUBLIC cxx_std_20)` when public headers need it; `CMAKE_CXX_EXTENSIONS OFF` for portable `-std=c++20`.
- `CMakePresets.json` for named configurations (debug, asan, tsan, release-hardened) so CI and developers run identical flags.
- Export installable targets with `install(TARGETS ... EXPORT)` and a `<Pkg>Config.cmake` so consumers use `find_package`.
- Tests: `enable_testing()`, `include(GoogleTest)`, `gtest_discover_tests(unit_tests)`; Catch2 v3 provides `catch_discover_tests`.

## Dependency management
- vcpkg manifest mode: `vcpkg.json` lists dependencies with a `builtin-baseline` commit that pins the registry snapshot; per-dependency `"version>="` constraints and `overrides` handle exceptions; triplets select architecture, linkage and CRT. Configure with `-DCMAKE_TOOLCHAIN_FILE=<vcpkg>/scripts/buildsystems/vcpkg.cmake`.
- Conan 2: `conanfile.txt` or `conanfile.py` plus profiles (compiler, version, `compiler.cppstd`, `compiler.libcxx`, build type) and `conan lock create` for lockfiles; the CMakeDeps and CMakeToolchain generators feed CMake.
- Build every dependency with the same compiler family, standard library, C++ standard ABI settings and runtime library (`/MD` vs `/MT` on MSVC). Mixing these causes link errors or runtime crashes.
- Record licences and run vulnerability scans on resolved versions (`dependency-engineering`, `software-supply-chain-security`).

## ABI stability
- Changes that break the ABI of a shared library: adding or reordering data members, changing virtual functions or their order, changing base classes, changing inline function bodies or templates used by clients, changing parameter or return types, changing exception specifications that affect mangling.
- Techniques: pimpl (`std::unique_ptr<Impl>` with out-of-line destructor), stable C interface (`extern "C"` with opaque handles) over a C++ implementation, symbol visibility (`-fvisibility=hidden` plus explicit export macros), inline namespaces for versioned symbols.
- Avoid standard library types in a stable binary interface across different toolchains; libstdc++ has a dual ABI for `std::string` and `std::list` (`_GLIBCXX_USE_CXX11_ABI`), and MSVC STL ABI is stable only within documented toolset ranges.
- Review with an ABI checker (libabigail `abidiff`, or `abi-compliance-checker`) and bump `SONAME`/major version on breaking changes.

## Testing with GoogleTest or Catch2
```cpp
#include <gtest/gtest.h>
#include "codec/varint.hpp"

struct VarintCase { std::vector<std::uint8_t> bytes; std::uint64_t value; };
class VarintDecode : public ::testing::TestWithParam<VarintCase> {};

TEST_P(VarintDecode, DecodesKnownValues) {
    auto r = codec::decode_varint(GetParam().bytes);
    ASSERT_TRUE(r.has_value());
    EXPECT_EQ(*r, GetParam().value);
}
INSTANTIATE_TEST_SUITE_P(Known, VarintDecode, ::testing::Values(
    VarintCase{{0x00}, 0}, VarintCase{{0x7f}, 127}, VarintCase{{0x80, 0x01}, 128}));

TEST(VarintDecodeErrors, RejectsTruncatedAndOverlong) {
    EXPECT_FALSE(codec::decode_varint({0x80}).has_value());
    EXPECT_FALSE(codec::decode_varint(std::vector<std::uint8_t>(11, 0xff)).has_value());
}
```
Catch2 equivalents: `TEST_CASE`, `SECTION`, `GENERATE` for data-driven cases. Run tests in randomised order (`--gtest_shuffle`) to expose order dependence.

## clang-tidy and TSan workflow
```sh
cmake --preset asan && cmake --build --preset asan && ctest --preset asan
cmake --preset tsan && cmake --build --preset tsan && ctest --preset tsan   # separate build: TSan cannot combine with ASan
run-clang-tidy -p build/asan -checks='-*,bugprone-*,cert-*,cppcoreguidelines-*,performance-*,concurrency-*' src/
```
- Keep a `.clang-tidy` at the root with enabled checks and `WarningsAsErrors` for the agreed set; justify each `NOLINT(check-name)`.
- TSan reports show two conflicting accesses with stacks and the threads' creation sites; fix by adding the missing synchronisation, not by suppressing.

## Profiling native code
- `perf stat ./bench` for counters; `perf record -g ./bench` then `perf report` (build with `-fno-omit-frame-pointer` or use `--call-graph dwarf`); flame graphs from `perf script`.
- valgrind `callgrind` for deterministic instruction counts (slow), `massif` or heaptrack for heap profiles, `cachegrind` for cache simulation.
- Microbenchmarks with Google Benchmark using `benchmark::DoNotOptimize`; compare runs with repetitions and report variance.
