# Firmware update parser: length overflow and resource leaks

## Diagnosis

```c
size_t total = hdr->count * hdr->record_size;   /* count, record_size: uint32_t */
uint8_t *buf = malloc(total);
...
memcpy(buf + i * hdr->record_size, src, hdr->record_size);  /* for i < count */
```

1. **Multiplication overflow.** Both operands are `uint32_t`, so the product is computed in 32-bit unsigned arithmetic **on both targets**. It wraps modulo 2³² *before* being widened to `size_t`. With `count = 0x10000001` and `record_size = 16`, `total = 16`, so `malloc(16)` succeeds, and the copy loop writes about 4 GB. That is a heap overflow from a crafted update image. On the 64-bit host the widening happens too late to help, so the bug reproduces there. (If the fields were `uint16_t`, integer promotion to `int` would add signed-overflow UB on top.) On the 32-bit MCU, `size_t` is 32 bits, so even a correctly computed product can exceed what `size_t` can represent.
2. **No semantic bounds.** Even without overflow, the header values are trusted. Nothing checks them against the actual image length, a maximum image size, or `record_size` being non-zero and sensible. `count = 0` or `record_size = 0` makes `malloc(0)`, which may return `NULL` or a unique pointer; either must be handled.
3. **`memcpy` source bounds.** The loop copies `count` records out of the input without checking that the input actually contains them. That is an out-of-bounds read.
4. **Leaks on failure paths.** Early `return`s skip `free(buf)` and `close(fd)`. On a long-running MCU with a small heap, repeated failed updates (a malicious or flaky sender) exhaust the heap and the descriptor table, and the device bricks until reboot.

## Fix: checked arithmetic, validation, single cleanup path

C99 has no `<stdckdint.h>` (that is C23), so use a portable check. Optionally use `__builtin_mul_overflow` when the compiler is GCC or Clang.

```c
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <errno.h>

#define FW_MAX_IMAGE_BYTES   ((size_t)512u * 1024u)   /* product limit: flash slot size */
#define FW_MAX_RECORD_BYTES  4096u

/* Returns 0 and sets *out on success; nonzero if a*b does not fit in size_t. */
static int mul_size(uint32_t a, uint32_t b, size_t *out)
{
#if defined(__GNUC__) || defined(__clang__)
    return __builtin_mul_overflow(a, b, out);
#else
    if (a != 0u && (size_t)b > SIZE_MAX / (size_t)a) return 1;
    *out = (size_t)a * (size_t)b;   /* widen BEFORE multiplying */
    return 0;
#endif
}

typedef enum { FW_OK = 0, FW_EIO, FW_EFORMAT, FW_ETOOBIG, FW_ENOMEM } fw_status;

fw_status fw_load(const char *path, struct fw_image *out)
{
    fw_status rc = FW_EIO;
    int fd = -1;
    uint8_t *buf = NULL;
    struct fw_header hdr;
    size_t total = 0;

    fd = open(path, O_RDONLY);
    if (fd < 0) goto cleanup;

    if (read_exact(fd, &hdr, sizeof hdr) != 0) { rc = FW_EIO; goto cleanup; }
    fw_header_from_le(&hdr);                      /* fix endianness explicitly */

    if (hdr.count == 0u || hdr.record_size == 0u ||
        hdr.record_size > FW_MAX_RECORD_BYTES) { rc = FW_EFORMAT; goto cleanup; }
    if (mul_size(hdr.count, hdr.record_size, &total) != 0 ||
        total > FW_MAX_IMAGE_BYTES)             { rc = FW_ETOOBIG; goto cleanup; }

    buf = malloc(total);
    if (buf == NULL) { rc = FW_ENOMEM; goto cleanup; }

    for (uint32_t i = 0; i < hdr.count; i++) {
        size_t off = (size_t)i * hdr.record_size;   /* < total, cannot overflow */
        if (read_exact(fd, buf + off, hdr.record_size) != 0) { rc = FW_EFORMAT; goto cleanup; }
    }

    out->data = buf;      /* ownership transferred to caller: free with fw_image_release */
    out->len  = total;
    buf = NULL;
    rc = FW_OK;

cleanup:
    free(buf);                    /* free(NULL) is a no-op */
    if (fd >= 0) (void)close(fd);
    return rc;
}
```

Key points:

- **Widen before multiplying**, and check against `SIZE_MAX` *and* a product limit (the flash slot size). The limit is the real guard on the MCU: a 200 MB "valid" product is still a denial of service.
- **Reading exactly `record_size` bytes per record** with a `read_exact` helper (which loops on short reads and `EINTR`) replaces `memcpy` from an unchecked source. If the parser works from an in-memory image instead, check `total <= image_len - sizeof hdr` before copying, writing the subtraction so it cannot underflow.
- **One exit path**: every acquisition is initialised to a sentinel (`-1`, `NULL`), and `cleanup` releases in reverse order. The success path transfers ownership and sets `buf = NULL`, so nothing is freed twice.
- Once `total` is validated, `(size_t)i * record_size < total`, so the loop offset cannot overflow.
- Declare the ownership contract in the header: "on `FW_OK`, caller releases with `fw_image_release()`". Also make `fw_image_release(NULL)` safe.
- Also worth checking: the header struct is read with `read_exact` into a properly aligned struct, not via a cast of a byte pointer (to avoid alignment and aliasing UB), and any signature or CRC check happens before the image is trusted.

## Verification on both targets

**Unit tests** (Unity or cmocka, built as C99 with `-std=c99 -Wall -Wextra -Wconversion -Wsign-conversion -Werror`):

| Case | Expected |
|---|---|
| `count=0x10000001, record_size=16` (wraps to 16 in 32-bit) | `FW_ETOOBIG`, no allocation larger than the limit |
| `count=UINT32_MAX, record_size=UINT32_MAX` | `FW_ETOOBIG` |
| `count` and `record_size` whose product is exactly `FW_MAX_IMAGE_BYTES`, then +1 record | `FW_OK`, then `FW_ETOOBIG` |
| `count=0` or `record_size=0` | `FW_EFORMAT` |
| Header claims 10 records, file holds 3 | `FW_EFORMAT` |
| Truncated header | `FW_EIO` |
| Valid image | `FW_OK`, bytes match |

**Leak and descriptor tests:** wrap `malloc`/`free` and `open`/`close` (link-time `--wrap`, or a test allocator) and count them. After every failing case assert `allocs == frees` and `opens == closes`. Also inject `malloc` failure to cover the `FW_ENOMEM` path.

**64-bit host:**

```sh
cmake -B build-asan -DCMAKE_C_FLAGS="-std=c99 -O1 -g -fsanitize=address,undefined \
  -fno-sanitize-recover=all -fno-omit-frame-pointer" && cmake --build build-asan
ctest --test-dir build-asan --output-on-failure
valgrind --leak-check=full --track-fds=yes --error-exitcode=1 ./build/fw_tests
```

The old code fails the wrap-around case under ASan (heap-buffer-overflow) and fails the fd check under `--track-fds`.

**32-bit coverage:** build the same tests with `-m32` on the host (same ASan and UBSan flags; ASan supports i386 Linux). That exercises the `size_t == 32 bits` path, where `SIZE_MAX` is the binding limit. Then run the test binary on the MCU itself, or in QEMU for the MCU's architecture, with the real toolchain (for example `arm-none-eabi-gcc -std=c99`). Sanitizers are usually unavailable there, so rely on the counting wrappers and the result codes. A `_Static_assert`-style check (or a C99 negative-array-size trick) that `FW_MAX_IMAGE_BYTES <= SIZE_MAX` documents the assumption at compile time.

**Fuzzing:** a libFuzzer harness feeds arbitrary bytes through an in-memory variant (`fw_parse(const uint8_t *, size_t, ...)`), built with `-fsanitize=fuzzer,address,undefined`. Run it for an agreed budget and commit any crash inputs as regression tests.

**Static analysis:** `gcc -fanalyzer` and `clang-tidy` with the `bugprone-*`, `cert-*` and `clang-analyzer-unix.Malloc` checks. Both detect leaked-on-path allocations and descriptors.

## Trade-offs and uncertainty

- `__builtin_mul_overflow` is not ISO C99. The fallback is portable and is what runs on compilers without it. Test both branches, for example by forcing the fallback with a macro in one CI job.
- Reading record by record costs extra syscalls or flash reads. If that matters, read the validated `total` in one `read_exact` call. The bounds logic is the same.
- `FW_MAX_IMAGE_BYTES` and `FW_MAX_RECORD_BYTES` must come from the partition layout. I have used placeholder values.
- The header layout, its endianness, and whether the MCU port uses POSIX `open`/`close` or a vendor file-system API are assumptions here. The single-cleanup structure applies either way.
