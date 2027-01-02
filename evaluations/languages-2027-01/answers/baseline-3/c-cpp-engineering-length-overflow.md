# C99 firmware update parser: length overflow and resource leaks

## Diagnosis

1. **Multiplication overflow.** `hdr->count * hdr->record_size` is computed in `uint32_t` arithmetic, because both operands are 32-bit. It wraps **before** the assignment to `size_t`, on both targets. On the 32-bit MCU `size_t` is 32 bits, so even a cast to `size_t` would still wrap. Example: `count = 0x10000`, `record_size = 0x10001` gives `total = 0x10000`, a 64 KiB buffer, while the copy loop writes about 4 GiB. That is a heap overflow and, in a firmware updater, a likely code-execution primitive.
2. **No validation against reality.** `count` and `record_size` are trusted even though the file or image size is known, and `record_size` may be smaller than the struct the code later reads.
3. **Leaks on failure paths.** Early `return`s skip `free(buf)` and `close(fd)`. On an MCU with a small heap, a few failed update attempts exhaust memory or descriptors and brick the update path.
4. Likely related: `read()` short reads not handled, `malloc(0)` when `total == 0`, and the header's endianness and packing assumed from a cast rather than decoded.

## Fix

### Overflow-checked size computation (portable C99)

```c
#include <stdint.h>
#include <stddef.h>
#include <errno.h>

#define FW_MAX_RECORDS      4096u
#define FW_MIN_RECORD_SIZE  sizeof(struct fw_record_hdr)
#define FW_MAX_RECORD_SIZE  4096u
#define FW_MAX_IMAGE_BYTES  (512u * 1024u)   /* product limit, fits the MCU */

static int checked_mul_size(size_t a, size_t b, size_t *out)
{
    if (a != 0 && b > SIZE_MAX / a) return -1;
    *out = a * b;
    return 0;
}
```

On GCC and Clang you can use `__builtin_mul_overflow(a, b, &out)`. Keep the portable version as a fallback, because some MCU toolchains (older IAR or Keil releases) don't have it.

### Parse with a single cleanup path

```c
int fw_parse(const char *path, struct fw_image *out)
{
    int rc = -EINVAL;
    int fd = -1;
    uint8_t *buf = NULL;
    struct fw_header hdr;
    size_t total;

    if (out == NULL || path == NULL) return -EINVAL;
    memset(out, 0, sizeof *out);

    fd = open(path, O_RDONLY);
    if (fd < 0) { rc = -errno; goto out; }

    if ((rc = read_full(fd, &hdr_raw, sizeof hdr_raw)) != 0) goto out;
    decode_header(&hdr_raw, &hdr);            /* explicit little-endian decode */

    if (hdr.count == 0 || hdr.count > FW_MAX_RECORDS ||
        hdr.record_size < FW_MIN_RECORD_SIZE || hdr.record_size > FW_MAX_RECORD_SIZE) {
        rc = -EINVAL; goto out;
    }
    if (checked_mul_size((size_t)hdr.count, (size_t)hdr.record_size, &total) != 0 ||
        total > FW_MAX_IMAGE_BYTES) {
        rc = -EOVERFLOW; goto out;
    }
    if (payload_bytes_available(fd, sizeof hdr_raw) < total) { rc = -EINVAL; goto out; }

    buf = malloc(total);
    if (buf == NULL) { rc = -ENOMEM; goto out; }

    if ((rc = read_full(fd, buf, total)) != 0) goto out;

    for (uint32_t i = 0; i < hdr.count; i++) {
        /* offset < total by construction: i < count, so i*record_size < total */
        const uint8_t *rec = buf + (size_t)i * hdr.record_size;
        if ((rc = validate_record(rec, hdr.record_size)) != 0) goto out;
    }

    out->data = buf;          /* ownership transferred */
    out->len = total;
    out->count = hdr.count;
    buf = NULL;
    rc = 0;

out:
    free(buf);                /* free(NULL) is a no-op */
    if (fd >= 0) close(fd);
    return rc;
}
```

`read_full` loops until all bytes arrive and treats EOF as an error:

```c
static int read_full(int fd, void *dst, size_t n)
{
    uint8_t *p = dst;
    while (n > 0) {
        ssize_t r = read(fd, p, n);
        if (r < 0) { if (errno == EINTR) continue; return -errno; }
        if (r == 0) return -EIO;   /* truncated */
        p += r; n -= (size_t)r;
    }
    return 0;
}
```

Key points:

- Widen each operand to `size_t` **before** multiplying and check for overflow. That alone is not enough on 32-bit, which is why there is also an explicit product cap (`FW_MAX_IMAGE_BYTES`) and a check against the bytes actually available.
- Also validate each record's internal length fields against `record_size`. Nested lengths are the next overflow.
- Decode the header explicitly from bytes (endianness, no struct-cast alignment issues).
- Give every function one exit (`goto out`) and one owner per resource. Set `out` only on success, and `fw_image_free(out)` releases it.
- On the MCU, consider avoiding `malloc` entirely. Parse into a static buffer of `FW_MAX_IMAGE_BYTES`, or stream records into flash one at a time with the signature verified, which removes the allocation failure path.
- Verify the update's signature or hash **before** trusting anything beyond the header, if the design allows.

## Verification on both targets

- **Unit tests** (Unity or CMocka; they run on the host and on target):
  - `count * record_size` exactly at `SIZE_MAX` and at `UINT32_MAX + 1` (wraps in 32-bit), e.g. `{0x10000, 0x10001}` → `-EOVERFLOW`/`-EINVAL`, with no allocation made.
  - `count = 0`; `record_size` below the minimum; header claiming more bytes than the file contains; truncated file at every offset.
  - A valid image round-trips.
- **Host, 64-bit**: build with `-fsanitize=address,undefined -fno-sanitize-recover` and run the tests. ASan/LSan reports leaks on every failure path, and any ASan finding fails the run.
- **Host, 32-bit simulation**: build the same tests with `-m32` (or for `i686` or `arm-linux-gnueabihf` under QEMU user mode) so `size_t` is 32 bits, also with ASan. This catches overflows that only wrap when `size_t` is 32 bits.
- **FD leak**: in the tests, compare the number of open FDs (`/proc/self/fd` count) before and after every failure case. Or wrap `open`/`close` with a mock that counts, which also works on target.
- **Allocation failure injection**: a `malloc` wrapper that fails on the Nth call; assert that no leaks occur and the correct error comes back.
- **Fuzzing**: a libFuzzer target over an in-memory variant (`fw_parse_mem(const uint8_t*, size_t)`, which also makes the parser more testable), built with ASan/UBSan, in both 64-bit and `-m32` builds.
- **Static analysis**: `-Wall -Wextra -Wconversion -Wsign-conversion`, clang-tidy (`bugprone-*`, `cert-*`), cppcheck, and the MISRA checker if the project uses it.
- **On target**: run the unit tests on the MCU (or a HIL rig) and track heap high-water and free-heap before and after 1,000 failed parse attempts. The values must be equal.

## Trade-offs and uncertainty

- Product caps (`FW_MAX_*`) reject some theoretically valid images. Derive them from the real flash layout and document them.
- `goto`-based cleanup is idiomatic C and permitted with care under MISRA (rule 15.1 is advisory); if your MISRA profile forbids it, use nested functions with a single return.
- The POSIX `open`/`read` APIs may not exist on the MCU (FatFS or a vendor HAL). The cleanup structure is the same; only the calls change.
- ASan doesn't run on the MCU itself, so on-target assurance comes from the caps, unit tests, heap watermarks and fuzzing on the host in 32-bit mode.
