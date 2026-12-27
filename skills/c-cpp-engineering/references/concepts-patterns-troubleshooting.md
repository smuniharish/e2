# C and C++ Engineering: key concepts, implementation patterns, troubleshooting

Detail moved out of [SKILL.md](../SKILL.md) so the skill stays small enough to load in full. Read it when the task needs it.

## Key concepts

- **Undefined behaviour (UB)**: the standard imposes no requirements; optimisers assume UB never happens and may delete checks that depend on it. Common UB: out-of-bounds access, use after lifetime end, signed integer overflow, null dereference, data races, misaligned or type-punned access violating aliasing rules, shifting by the type width or more, reading uninitialised automatic objects (C: indeterminate values; C++: UB for most types), modifying a string literal, missing `return` in a non-void C++ function.
- **Implementation-defined and unspecified behaviour**: documented per compiler (`char` signedness, `int` width) or unconstrained among options (argument evaluation order); portable code avoids relying on them.
- **Object lifetime**: storage duration (static, thread, automatic, allocated/dynamic) bounds lifetime. Pointers, references, iterators and views (`std::string_view`, `std::span`) dangle when the referent dies or a container reallocates.
- **RAII (C++)**: acquisition in a constructor, release in the destructor; destructors run on every scope exit including exceptions. `std::unique_ptr` expresses sole ownership, `std::shared_ptr` shared ownership with atomic reference counting, `std::weak_ptr` breaks cycles. Raw pointers and references are non-owning.
- **Value categories and move semantics (C++)**: moving transfers resources from an rvalue and leaves the source in a valid but unspecified state. `std::move` is only a cast. Since C++17, copy elision from prvalues is guaranteed.
- **Rule of zero/five (C++)**: types that only hold RAII members declare none of the special members; a type that manages a resource directly defines or deletes all five (destructor, copy/move constructors, copy/move assignment).
- **Exceptions and `noexcept`**: a `noexcept` function that throws calls `std::terminate`; destructors are implicitly `noexcept`. Containers move elements during reallocation only if the move constructor is `noexcept` (or the type is not copyable).
- **Memory model**: C11 and C++11 define threads, atomics and happens-before; a data race on a non-atomic object is UB. `memory_order_seq_cst` is the default; weaker orders need a documented reason.
- **ABI**: the binary contract (layout, name mangling, calling convention, exception and RTTI model, standard library types). Changing a class's members, virtual functions or inline functions in a shared-library header breaks consumers built against the old header.
- **Standards (ISO/IEC)**: C11 (9899:2011), C17 (9899:2018, defect fixes), C23 (9899:2024, adopted 2024); C++17 (14882:2017), C++20 (14882:2020), C++23 (published by ISO in 2024; WG21's public draft is N4950). C++26 was technically completed by WG21 in 2026; check its ISO publication status before claiming conformance.

## Implementation patterns

CMake target with warnings, standard level and a sanitizer option:
```cmake
cmake_minimum_required(VERSION 3.25)
project(codec LANGUAGES C CXX)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

add_library(codec src/codec.cpp src/crc.c)
target_compile_features(codec PUBLIC cxx_std_20)           # consumers also need C++20 for the headers
set_target_properties(codec PROPERTIES C_STANDARD 17 C_STANDARD_REQUIRED ON C_EXTENSIONS OFF
                                       CXX_EXTENSIONS OFF)
target_include_directories(codec PUBLIC $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
                                        $<INSTALL_INTERFACE:include>)
target_compile_options(codec PRIVATE
  $<$<CXX_COMPILER_ID:GNU,Clang,AppleClang>:-Wall -Wextra -Wpedantic -Wshadow -Wconversion -Wsign-conversion -Wformat=2>
  $<$<CXX_COMPILER_ID:MSVC>:/W4 /permissive->)

option(CODEC_SANITIZE "Build with ASan and UBSan" OFF)
if(CODEC_SANITIZE)
  target_compile_options(codec PUBLIC -fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer)
  target_link_options(codec PUBLIC -fsanitize=address,undefined)
endif()
```

C: single cleanup path and checked size arithmetic:
```c
#include <stdckdint.h>   /* C23; on older compilers use __builtin_mul_overflow */
#include <stdio.h>
#include <stdlib.h>

int load_records(const char *path, size_t count, size_t rec_size, unsigned char **out) {
    int rc = -1;
    unsigned char *buf = NULL;
    FILE *f = NULL;
    size_t total;

    *out = NULL;
    if (ckd_mul(&total, count, rec_size)) return -1;          /* overflow: reject */
    if ((f = fopen(path, "rb")) == NULL) goto cleanup;
    if ((buf = malloc(total ? total : 1)) == NULL) goto cleanup;
    if (fread(buf, 1, total, f) != total) goto cleanup;
    *out = buf;
    buf = NULL;                                                 /* ownership transferred */
    rc = 0;
cleanup:
    free(buf);
    if (f) fclose(f);
    return rc;
}
```

C++: rule of zero with a RAII handle and `std::expected` (C++23):
```cpp
#include <cstdio>
#include <expected>
#include <memory>
#include <string>
#include <vector>

struct FileCloser { void operator()(std::FILE* f) const noexcept { if (f) std::fclose(f); } };
using File = std::unique_ptr<std::FILE, FileCloser>;

enum class LoadError { open_failed, read_failed };

std::expected<std::vector<std::byte>, LoadError> load(const std::string& path, std::size_t n) {
    File f{std::fopen(path.c_str(), "rb")};
    if (!f) return std::unexpected(LoadError::open_failed);
    std::vector<std::byte> buf(n);
    if (std::fread(buf.data(), 1, n, f.get()) != n) return std::unexpected(LoadError::read_failed);
    return buf;                                     // f closed by its destructor on every path
}
```

Release hardening (GCC/Clang on Linux; adjust per toolchain and verify support):
```text
-O2 -Wall -Wformat=2 -Werror=format-security -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=3
-D_GLIBCXX_ASSERTIONS -fstack-protector-strong -fstack-clash-protection
-fPIE -pie -Wl,-z,relro -Wl,-z,now -Wl,-z,noexecstack
# x86_64: -fcf-protection=full   aarch64: -mbranch-protection=standard
```
Language-specific detail is in the reference files.

## Troubleshooting

- Segfault: rerun under ASan for the allocation and free stacks; without a sanitizer build, take a core dump (`ulimit -c unlimited`, `coredumpctl`) and inspect with `gdb -ex bt`.
- Heisenbugs that vanish with logging: suspect a data race or uninitialised memory; run TSan and MSan or valgrind memcheck.
- Valgrind and ASan disagree: they are not used together; ASan catches stack and global overflows valgrind misses, valgrind works on uninstrumented binaries.
- Sanitizer reports in third-party code: confirm with an instrumented build of that dependency before suppressing; suppressions files must be narrow and reviewed.
- Slow code: `perf record -g --call-graph dwarf ./app` then `perf report`; for cache behaviour `perf stat -e cache-misses,cache-references`; for heap profile valgrind massif or heaptrack.
- Unexpected compiler flags: `cmake --build build -v` or the `compile_commands.json` entry shows the exact command; `cc -O2 -dM -E - </dev/null` lists predefined macros.
