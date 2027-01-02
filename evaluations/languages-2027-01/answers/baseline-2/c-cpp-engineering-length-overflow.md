# Fixing the firmware update parser: length overflow and resource leaks

## Diagnosis

```c
size_t total = hdr->count * hdr->record_size;   /* uint32_t * uint32_t */
uint8_t *buf = malloc(total);
for (i = 0; i < hdr->count; i++) memcpy(buf + i*hdr->record_size, src, hdr->record_size);
```

1. **The multiplication overflows before the widening.** Both operands are `uint32_t`, so the product is computed in 32 bits and wraps modulo 2³², even on the 64-bit host where `size_t` is 64 bits. On the 32-bit MCU `size_t` is 32 bits anyway. Take `count = 0x40000001, record_size = 4`: `total = 4`, `malloc(4)` succeeds, and the copy loop writes about 4 GiB, a heap overflow driven by an attacker-controlled header. Signedness can also be an issue: if the fields are `uint16_t`, integer promotion turns them into `int`, and the multiply can overflow signed `int`, which is UB.
2. **Nothing checks the header against reality.** Nothing confirms `count * record_size` matches the bytes actually in the file or the flash slot, or that `malloc` didn't return `NULL`. `malloc(0)` can return non-NULL, and zero-sized records have to be handled.
3. **Leaks on error paths.** Early `return -1` skips `free(buf)` and `close(fd)`. On an MCU without an MMU, repeated failed update attempts (from an attacker, or flaky transport) exhaust the heap and file descriptors until the device bricks or reboots.

## Fixes

### Overflow-safe size computation

```c
#include <stdint.h>
#include <stddef.h>

#define FW_MAX_IMAGE_SIZE   (512u * 1024u)   /* platform policy: flash slot size */
#define FW_MAX_RECORD_SIZE  4096u

typedef enum { FW_OK = 0, FW_EIO, FW_EFORMAT, FW_ETOOBIG, FW_ENOMEM } fw_err;

static fw_err checked_total(uint32_t count, uint32_t rec_size, size_t *out)
{
    if (count == 0 || rec_size == 0 || rec_size > FW_MAX_RECORD_SIZE)
        return FW_EFORMAT;
    /* Division-based check is portable C99 and independent of size_t width. */
    if (count > SIZE_MAX / rec_size)
        return FW_ETOOBIG;
    size_t total = (size_t)count * (size_t)rec_size;   /* widen BEFORE multiply */
    if (total > FW_MAX_IMAGE_SIZE)
        return FW_ETOOBIG;
    *out = total;
    return FW_OK;
}
```

On GCC and Clang you can use `__builtin_mul_overflow(count, rec_size, &total)` instead. It's clearer and compiles to a single flag check. Keep the division fallback for other toolchains (IAR, older ARMCC) behind a macro. The `FW_MAX_IMAGE_SIZE` policy cap matters as much as the overflow check: a non-overflowing but huge allocation is still a DoS on an MCU.

Also validate `total` against the actual payload length (`file_size - header_size`, or the transport's declared length), and reject a mismatch.

### Single-exit cleanup (goto pattern)

```c
fw_err fw_load(const char *path, fw_image *img)
{
    fw_err rc = FW_EIO;
    int fd = -1;
    uint8_t *buf = NULL;
    fw_header hdr;
    size_t total;

    img->data = NULL; img->len = 0;

    fd = open(path, O_RDONLY);
    if (fd < 0) goto out;

    if (read_full(fd, &hdr, sizeof hdr) != 0) { rc = FW_EIO; goto out; }
    /* convert from wire endianness explicitly; never trust struct layout */
    uint32_t count    = le32_to_host(hdr.count);
    uint32_t rec_size = le32_to_host(hdr.record_size);

    rc = checked_total(count, rec_size, &total);
    if (rc != FW_OK) goto out;

    buf = malloc(total);
    if (buf == NULL) { rc = FW_ENOMEM; goto out; }

    for (uint32_t i = 0; i < count; i++) {
        /* i * rec_size < total, already proven not to overflow */
        if (read_full(fd, buf + (size_t)i * rec_size, rec_size) != 0) { rc = FW_EIO; goto out; }
    }
    if (!at_eof(fd)) { rc = FW_EFORMAT; goto out; }   /* trailing bytes */

    img->data = buf; img->len = total;
    buf = NULL;                  /* ownership transferred */
    rc = FW_OK;
out:
    free(buf);                   /* free(NULL) is a no-op */
    if (fd >= 0) close(fd);
    return rc;
}
```

`read_full` loops over short reads and `EINTR`, and returns an error on premature EOF. Never `memcpy` from a source buffer unless its length is also checked: if the records come from an in-memory blob instead of a file, check `src_len >= total` first.

On MCUs where heap use after boot is discouraged, a better option is to skip `malloc` entirely. Stream the records into the flash slot or a static buffer of `FW_MAX_IMAGE_SIZE`, verifying a signature or CRC as you go. That removes the allocation failure mode altogether.

## Verification on both targets

1. **Unit tests** (Unity or CMocka, which run on both host and target) for `checked_total`:
   - `(0x40000001, 4)` returns `FW_ETOOBIG` on both, where previously it gave 4 on both.
   - `(0x10000, 0x10000)` returns `FW_ETOOBIG`. It wraps to 0 in 32-bit arithmetic.
   - `(UINT32_MAX, UINT32_MAX)`, `(0, n)` and `(n, 0)` return errors.
   - `(1, FW_MAX_IMAGE_SIZE)` and the exact boundaries `FW_MAX_IMAGE_SIZE` and `FW_MAX_IMAGE_SIZE+1` behave as expected.
2. **32-bit coverage without hardware:** build the host tests with `-m32` (`gcc -m32 -std=c99`) so `SIZE_MAX == 2³²−1` and the `SIZE_MAX / rec_size` branch is exercised. Then run the same suite on the MCU or in QEMU (`qemu-system-arm -M lm3s6965evb`, or the vendor's simulator) via semihosting. Add `_Static_assert`-style checks (or the C99 negative-array trick) that document the `sizeof(size_t)` assumptions.
3. **Sanitizers on the host:** `-fsanitize=address,undefined -fno-sanitize-recover=all` with `-fsanitize=unsigned-integer-overflow` (Clang), run on crafted header files. The old code triggers an ASan heap-buffer-overflow. The new code is clean.
4. **Leak and fd tests:** use a fault-injecting `malloc` or `read` shim (link-time wrap with `-Wl,--wrap=malloc`) that fails on call N. For every N, call `fw_load` and assert there are no leaks (ASan's LeakSanitizer or Valgrind `--leak-check=full --track-fds=yes`) and that the open-fd count is unchanged (compare `/proc/self/fd` before and after).
5. **Fuzzing:** a libFuzzer harness that feeds bytes to an in-memory variant `fw_parse(const uint8_t*, size_t, fw_image*)`, built with ASan and UBSan. Run both a `-m32` and a 64-bit build.
6. **Static analysis:** `-Wall -Wextra -Wconversion -Wsign-conversion`, plus `clang --analyze` or cppcheck, which catch the leak paths. Consider MISRA-C checks if the product requires them.

## Trade-offs and uncertainty

- The image-size and record-size caps are product decisions tied to the flash layout. Pick them from the partition table.
- `goto out` is idiomatic C cleanup. It's MISRA-advisory but widely accepted, and the alternative of nested `if`s is harder to review.
- The division check costs one divide on MCUs without hardware division (Cortex-M0), which is negligible per update. `__builtin_mul_overflow` avoids even that.
- I assumed POSIX-like `open`/`read`. On bare metal, replace them with the flash or transport API, but keep the same ownership and cleanup structure.
- This fixes memory safety, not authenticity. A firmware image must also be signature-verified before it's used or installed.
