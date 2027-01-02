# C99 firmware update parser: length overflow and resource leaks

## Diagnosis

```c
size_t total = hdr->count * hdr->record_size;   /* both uint32_t */
uint8_t *buf = malloc(total);
... memcpy(buf + i*hdr->record_size, src, hdr->record_size) for i < count ...
```

1. **The multiplication overflows before it is widened.** `uint32_t * uint32_t` is computed in 32-bit unsigned arithmetic (on common platforms where `int` is 32-bit) and wraps modulo 2^32. Only then is the result converted to `size_t`. So on the **64-bit host** the wrap still happens, and `size_t` being 64 bits doesn't help. On the **32-bit MCU**, `size_t` is 32 bits anyway. Example: `count = 0x10000`, `record_size = 0x10001` gives `total = 0x10000`. malloc succeeds with 64 KiB, and the copy loop writes about 4 GiB: a heap overflow, which means code execution in a firmware updater.
2. **The copy loop trusts `count`** and never checks the bytes actually available in the input (file or stream). That is an out-of-bounds read, or use of uninitialised data on short reads.
3. **`malloc(0)`** can happen when either field is zero. It may return NULL or a unique pointer; both need a defined policy.
4. **Leaks on error paths.** Early `return -1` after `malloc`/`open` leaks the buffer and the fd. In a long-running updater, or after repeated retries, this exhausts the small MCU heap and the fd table.
5. Also check: is `hdr` itself read with enough bytes? Is the header endianness handled? Is `i * record_size` in the loop also overflow-free? (It is, once `total` is proven not to overflow.)

## Fixes

### 1. A portable checked multiplication plus semantic limits

```c
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>

#define FW_MAX_RECORDS      4096u
#define FW_MAX_RECORD_SIZE  4096u
#define FW_MAX_IMAGE_BYTES  (512u * 1024u)   /* product limit: flash size */

static bool mul_size_checked(size_t a, size_t b, size_t *out)
{
    if (a != 0 && b > SIZE_MAX / a) return false;
    *out = a * b;
    return true;
}
```

This is C99-portable. On GCC/Clang, `__builtin_mul_overflow(a, b, &out)` is equivalent and more efficient. Don't depend on it if another compiler (IAR, Keil) is in play, or wrap it in a macro.

Domain limits matter more than overflow checks. The image has to fit in flash, so reject anything larger before allocating. That also stops attacker-controlled large mallocs on a device with, say, 64 KiB of RAM.

### 2. A single-exit cleanup pattern

```c
typedef enum { FW_OK = 0, FW_EIO, FW_EFORMAT, FW_ETOOBIG, FW_ENOMEM } fw_err;

fw_err fw_load(const char *path, uint8_t **out_buf, size_t *out_len)
{
    fw_err rc = FW_EFORMAT;
    int fd = -1;
    uint8_t *buf = NULL;
    struct fw_header hdr;
    size_t total = 0;

    *out_buf = NULL;
    *out_len = 0;

    fd = open(path, O_RDONLY);
    if (fd < 0) { rc = FW_EIO; goto out; }

    if (read_exact(fd, &hdr, sizeof hdr) != 0) { rc = FW_EIO; goto out; }
    hdr.count       = le32_to_cpu(hdr.count);
    hdr.record_size = le32_to_cpu(hdr.record_size);

    if (hdr.count == 0 || hdr.record_size == 0 ||
        hdr.count > FW_MAX_RECORDS || hdr.record_size > FW_MAX_RECORD_SIZE) {
        rc = FW_EFORMAT; goto out;
    }
    if (!mul_size_checked((size_t)hdr.count, (size_t)hdr.record_size, &total) ||
        total > FW_MAX_IMAGE_BYTES) {
        rc = FW_ETOOBIG; goto out;
    }

    buf = malloc(total);
    if (buf == NULL) { rc = FW_ENOMEM; goto out; }

    for (uint32_t i = 0; i < hdr.count; i++) {
        /* i * record_size < total, proven above; no overflow */
        if (read_exact(fd, buf + (size_t)i * hdr.record_size, hdr.record_size) != 0) {
            rc = FW_EIO; goto out;
        }
    }

    *out_buf = buf;          /* transfer ownership */
    *out_len = total;
    buf = NULL;
    rc = FW_OK;

out:
    free(buf);               /* free(NULL) is a no-op */
    if (fd >= 0) close(fd);
    return rc;
}
```

`read_exact` loops over `read()`, handles `EINTR` and short reads, and returns an error on EOF before `n` bytes. It replaces any `memcpy` from a source buffer of unchecked length. If the source is an in-memory blob, check `total <= blob_len - sizeof hdr` (compared in that order, so the subtraction can't underflow) before copying.

**Notes:**
- The casts to `size_t` come *before* the multiplication, so on 64-bit it can't overflow for 32-bit inputs, and on 32-bit the checked multiply catches it. The explicit limits make both targets behave the same.
- On the MCU there may be no `open`/`close`; the same pattern applies to flash or stream handles. Many firmware projects ban `malloc` entirely. A statically allocated, size-checked staging buffer (or streaming each record straight to the flash write routine) removes the leak class altogether, and is what I'd recommend for the MCU build.
- Verify the image signature/CRC before acting on its content. Length checks only prevent memory corruption; they don't establish authenticity.

## Showing it's fixed on both targets

1. **Unit tests** (Unity, CMocka or plain asserts), compiled for both targets:
   - `count=0x10000, record_size=0x10001` → `FW_ETOOBIG` (the original wrap case)
   - `count=UINT32_MAX, record_size=2` → rejected
   - `count=0` or `record_size=0` → `FW_EFORMAT`
   - header claims N records but the file is truncated → `FW_EIO`, no leak
   - exactly `FW_MAX_IMAGE_BYTES` → OK; one more byte → rejected
   - `mul_size_checked` table tests around `SIZE_MAX` boundaries. On the 64-bit host, also test with `SIZE_MAX`-derived values computed via `sizeof(size_t)`.
2. **Host sanitizers:** `-fsanitize=address,undefined -fno-sanitize-recover=all` plus `-fsanitize=unsigned-integer-overflow` (Clang). Unsigned wrap isn't UB, so this is an extra check. LeakSanitizer (part of ASan) fails the test on any leaked buffer. Valgrind `--leak-check=full --track-fds=yes` catches the fd leak.
3. **Fault injection:** wrap `malloc` and `read` (linker `--wrap=malloc`, or a test shim) to fail on the Nth call, and iterate N over every call site. Assert there are no leaks and the fd count is unchanged. On Linux, compare `/proc/self/fd` before and after.
4. **The 32-bit target:**
   - Build the host tests as **`-m32`** (or for an `i386`/`armhf` toolchain under QEMU user mode). This gives 32-bit `size_t` semantics with sanitizers available.
   - Cross-compile the same tests for the MCU and run them on hardware or in QEMU system mode (for example `qemu-system-arm -M lm3s6965evb` for Cortex-M). Use a test heap that tracks allocations (wrap `malloc`/`free` with counters) and assert the counter is zero at the end.
   - Add `_Static_assert` (C11), or a C99 negative-array-size trick, if the code relies on assumptions such as `sizeof(size_t) >= 4`.
5. **Fuzzing:** a libFuzzer/AFL++ harness over an in-memory `fw_parse(const uint8_t*, size_t)` variant, built with ASan on the host and also with `-m32`.
6. **Static analysis:** `clang --analyze` / `scan-build`, cppcheck, and `-Wconversion -Wsign-conversion -Wextra`. These flag the implicit narrowing and the leaks on error paths. MISRA tooling if the project already uses it.

## Trade-offs and uncertainty

- The `FW_MAX_*` values are placeholders. They have to come from the flash layout and the format spec; if they are too tight, legitimate images are rejected.
- `goto`-based cleanup is idiomatic in C and the easiest to audit. Some MISRA profiles discourage it (it is advisory in MISRA C:2012, Rule 15.1). Nested single-exit functions are the alternative.
- Streaming records to flash without buffering saves RAM, but it needs a rollback (A/B slots) if the image later fails validation.
- I assumed `int` is 32-bit on both targets. On a 16-bit `int` platform, integer promotion rules differ, but `uint32_t` arithmetic still wraps modulo 2^32.
