# C specifics

Detail for `c-cpp-engineering` on C (C11, C17, C23). Feature availability depends on the compiler and C library version; confirm with the toolchain in use (`__STDC_VERSION__`: 201112L for C11, 201710L for C17, 202311L for C23).

## Undefined behaviour catalogue
| UB | Typical trigger | Safe form |
|---|---|---|
| Out-of-bounds read/write | `buf[len]`, unchecked `memcpy` length | Validate index `< len` and copy length `<= dst_size` before access |
| Use after free / lifetime end | Returning pointer to local, using pointer after `free` or `realloc` | Return caller-owned buffers; assign `realloc` result to a temporary and replace the original only on success |
| Signed integer overflow | `int total = a * b;` | Check with `ckd_add/ckd_sub/ckd_mul` (C23 `<stdckdint.h>`) or `__builtin_*_overflow` (GCC/Clang) |
| Shift out of range | `1 << 31` on 32-bit `int`, shift by `>= width` | Shift unsigned values (`1u << n`) with `n < width` checked |
| Null dereference | Unchecked `malloc`, `fopen` | Check every result |
| Strict aliasing violation | `*(uint32_t *)bytes` | `memcpy(&v, bytes, sizeof v)` (compilers optimise it) |
| Misaligned access | Casting packed buffer pointers | `memcpy` into an aligned object |
| Uninitialised automatic read | `int x; if (cond) x = 1; use(x);` | Initialise at declaration; `-Wuninitialized`, MSan |
| Modifying string literal | `char *s = "abc"; s[0] = 'x';` | `char s[] = "abc";` or `const char *` |
| Data race | Two threads writing a plain variable | `_Atomic` or `mtx_t`/`pthread_mutex_t` |
| Double `free` | Two error paths freeing the same buffer | Single cleanup label; set to `NULL` after transfer |
| `memcpy` with overlapping regions | Shifting within one buffer | `memmove` |

## Integer and size safety
- Use `size_t` for sizes and indices; enable `-Wconversion -Wsign-conversion` and fix each warning rather than casting it away.
- Check before allocating: `if (ckd_mul(&bytes, n, sizeof *p)) return EOVERFLOW;` or use `calloc(n, sizeof *p)`, which checks multiplication.
- Parse numbers with `strtol`/`strtoull` and check `errno == ERANGE`, `endptr`, and the target range; `atoi` reports no errors.
- Character classification: pass `unsigned char` values to `<ctype.h>` functions (`isdigit((unsigned char)c)`); negative `char` is UB.

## Strings and formatting
- Prefer explicit-length APIs: `snprintf` (check the return value for truncation: result `>= size`), `memcpy` with validated length; avoid `strcpy`, `strcat`, `sprintf` and `gets` (removed in C11).
- `strncpy` does not guarantee termination; avoid it for strings. Annex K (`strcpy_s` etc.) is optional and not provided by glibc or musl.
- Never use untrusted data as a format string; enable `-Wformat=2 -Werror=format-security`, and annotate wrappers with `__attribute__((format(printf, N, M)))`.

## Resource management patterns
- One owner per allocation; document "caller frees with `x_free`" in the header next to the prototype.
- Paired lifecycle functions for opaque types: `x_t *x_create(...)` / `void x_destroy(x_t *)`, with `x_destroy(NULL)` a no-op.
- `goto cleanup` with resources released in reverse acquisition order is the idiomatic single-exit pattern; GCC/Clang `__attribute__((cleanup(fn)))` is a non-portable alternative.
- `realloc` pattern:
  ```c
  void *tmp = realloc(p, new_size);
  if (tmp == NULL) { /* p still valid; handle error */ }
  else p = tmp;
  ```
- Close file descriptors and `FILE *` on every path; check `fclose` return for buffered writes.

## Standard levels (feature map)
| Feature | Level |
|---|---|
| `_Static_assert`, `_Alignas`/`_Alignof`, `_Noreturn`, anonymous structs/unions, `_Generic` | C11 |
| `<threads.h>` and `<stdatomic.h>` (optional; check `__STDC_NO_THREADS__`, `__STDC_NO_ATOMICS__`) | C11 |
| Annex K bounds-checked interfaces (optional, rarely implemented) | C11 |
| Defect fixes only, no new features | C17 |
| `nullptr`, `true`/`false`/`bool` as keywords, `static_assert` keyword, `[[nodiscard]]`/`[[maybe_unused]]`/`[[deprecated]]` attributes | C23 |
| `typeof`, `constexpr` objects, `#embed`, `#elifdef`, binary literals, digit separators | C23 |
| `<stdckdint.h>` checked arithmetic, `memset_explicit`, `_BitInt(N)` | C23 |
| Two's complement representation required; K&R-style function definitions removed; `()` means no parameters | C23 |

Use `-std=c17` or `-std=c23` (older compilers: `-std=c2x`) rather than the compiler default; `gnu` dialects enable extensions and should be a deliberate choice.

## Concurrency in C
- C11 `<stdatomic.h>`: `atomic_int`, `atomic_load_explicit`, `atomic_store_explicit`, `atomic_fetch_add_explicit`; default `memory_order_seq_cst`; use acquire/release pairs only with a written happens-before argument.
- `volatile` is for memory-mapped I/O and signal-handler `sig_atomic_t` flags, not for inter-thread synchronisation.
- Use `<threads.h>` (`thrd_create`, `mtx_lock`, `cnd_wait`) where available, otherwise POSIX threads; always recheck the predicate in a loop around condition waits.
- Signal handlers may only call async-signal-safe functions; set a `volatile sig_atomic_t` flag and handle work in the main loop.

## Hardening verification (Linux, ELF)
```sh
readelf -h app | grep Type                 # DYN for PIE executables
readelf -d app | grep -E 'BIND_NOW|FLAGS'  # BIND_NOW / FLAGS_1 NOW for full RELRO
readelf -l app | grep -E 'GNU_RELRO|GNU_STACK'   # GNU_STACK should be RW, not RWE
nm -D app | grep -E '__stack_chk_fail|_chk@'      # stack protector and fortified calls present
```
`_FORTIFY_SOURCE` needs optimisation (`-O1` or higher) and glibc support; `_FORTIFY_SOURCE=3` needs GCC 12 or a supporting Clang. Do not combine fortify with ASan builds. GCC 14 adds `-fhardened`, which enables a curated hardening set on supported targets.

## Fuzzing a C parser with libFuzzer
```c
/* fuzz_header.c */
#include <stddef.h>
#include <stdint.h>
#include "header.h"

int LLVMFuzzerTestOneInput(const uint8_t *data, size_t size) {
    struct header h;
    if (parse_header(data, size, &h) == 0) {
        header_release(&h);
    }
    return 0;
}
```
```sh
clang -g -O1 -fsanitize=fuzzer,address,undefined -fno-sanitize-recover=all \
  fuzz_header.c src/header.c -Iinclude -o fuzz_header
./fuzz_header -max_total_time=600 corpus/
./fuzz_header crash-<hash>      # reproduce a finding; add the input as a regression test
```
The target must tolerate any input, must not call `exit`, and should be deterministic. The same function signature works with other engines such as AFL++.

## Testing C code
- Compile the C library as C with its real flags, and link it into tests (CTest plus a C framework such as Unity or cmocka, or GoogleTest/Catch2 calling the C API through `extern "C"` headers).
- Test the error paths: allocation failure (inject with a wrapper allocator), short reads, truncated inputs and maximum sizes.
- Run the suite under ASan+UBSan and valgrind memcheck (`valgrind --leak-check=full --error-exitcode=1 ./tests`) as separate jobs.

## Static analysis for C
- GCC `-fanalyzer` (C focus) and the Clang Static Analyzer (`scan-build`) find leaks, double frees and null dereferences across paths.
- clang-tidy `bugprone-*`, `cert-*` (CERT C aliases) and `clang-analyzer-*` checks run from `compile_commands.json`.
- Coding subsets (MISRA C) are owned by `safety-critical-engineering` and `embedded-systems`.
