# Firmware update parser: length overflow and leaked resources

## Diagnosis

```c
size_t total = hdr->count * hdr->record_size;   /* both uint32_t */
uint8_t *buf = malloc(total);
/* ... memcpy count records ... */
```

1. **The multiplication wraps on both targets.** With `uint32_t` operands, the multiplication happens in 32-bit unsigned arithmetic (after the usual conversions, with a 32-bit `int`) and is only *then* converted to `size_t`. A 64-bit `size_t` on the test host does **not** help. `count = 0x40000001, record_size = 4` gives `total = 4`. Unsigned wraparound is defined behaviour, so UBSan's default checks stay silent. The result is still wrong.
2. **A small allocation followed by a large copy is a heap overflow.** The loop copies `count` records of `record_size` bytes into a 4-byte buffer. The update image is attacker-influenced input (a network or USB update path), so this is a classic code-execution primitive on an MCU with no MMU or ASLR.
3. **The copy length isn't checked against the source.** Even when `total` is correct, nothing verifies that the input contains `total` bytes after the header. That's an out-of-bounds read.
4. **Unchecked `malloc`**: on an MCU, `NULL` is a realistic result, and writing through it may hit address 0 (vector table or flash) silently.
5. **Early returns leak `buf` and the fd.** After a few failed update attempts, a device with a small heap can't allocate anymore, and descriptor leaks exhaust the (often tiny) fd table.

If `count` or `record_size` is ever held in a signed `int`, the overflow becomes undefined behaviour, and the optimiser may remove later checks.

## Fix 1: a checked size computation (C99-compatible)

C23's `ckd_mul` isn't available in C99, so write the check portably against the real limits:

```c
#include <stdint.h>
#include <stddef.h>

#define FW_MAX_RECORD_SIZE  4096u
#define FW_MAX_IMAGE_BYTES  (512u * 1024u)   /* product limit: fits RAM/flash staging area */

typedef enum { FW_OK = 0, FW_EINVAL, FW_ETOOBIG, FW_ETRUNC, FW_ENOMEM, FW_EIO } fw_status;

/* Computes count*size into *out. Fails instead of wrapping. */
static fw_status fw_checked_total(uint32_t count, uint32_t size, size_t *out)
{
    if (count == 0u || size == 0u || size > FW_MAX_RECORD_SIZE)
        return FW_EINVAL;
    /* Division-based check: valid in C99 for any width of size_t. */
    if ((size_t)count > FW_MAX_IMAGE_BYTES / (size_t)size)
        return FW_ETOOBIG;
    *out = (size_t)count * (size_t)size;      /* cannot exceed FW_MAX_IMAGE_BYTES */
    return FW_OK;
}
```

- Both operands are widened **before** multiplying, and the product is bounded by a product limit that is much smaller than `SIZE_MAX` on either target. A `SIZE_MAX / size` check alone would allow a 4 GiB allocation on the host and 4 GiB is meaningless on the MCU, so the policy cap matters more.
- If the toolchain is GCC or Clang on both targets, `__builtin_mul_overflow` is an alternative. Keep the policy cap anyway.
- Add `_Static_assert`-style guards (C99: use the negative-array-size trick) that `FW_MAX_IMAGE_BYTES <= SIZE_MAX`.

## Fix 2: validate the source length, then copy once

```c
fw_status fw_load(int fd, const struct fw_hdr *hdr, size_t payload_avail, uint8_t **out, size_t *out_len)
{
    fw_status st = FW_OK;
    uint8_t *buf = NULL;
    size_t total = 0;

    *out = NULL; *out_len = 0;

    st = fw_checked_total(hdr->count, hdr->record_size, &total);
    if (st != FW_OK) goto cleanup;
    if (total > payload_avail) { st = FW_ETRUNC; goto cleanup; }

    buf = malloc(total);
    if (buf == NULL) { st = FW_ENOMEM; goto cleanup; }

    for (uint32_t i = 0; i < hdr->count; i++) {
        size_t off = (size_t)i * hdr->record_size;          /* < total, proven above */
        st = read_exact(fd, buf + off, hdr->record_size);   /* loops on short reads, EINTR */
        if (st != FW_OK) goto cleanup;
    }

    *out = buf; *out_len = total;
    buf = NULL;                                             /* ownership transferred */

cleanup:
    free(buf);                                              /* free(NULL) is a no-op */
    return st;
}
```

The function that opens the fd closes it, also through a single exit:

```c
fw_status fw_update_from_path(const char *path)
{
    fw_status st = FW_OK;
    int fd = -1;
    uint8_t *img = NULL;
    size_t len = 0;
    struct fw_hdr hdr;

    fd = open(path, O_RDONLY);
    if (fd < 0) { st = FW_EIO; goto cleanup; }
    st = read_header(fd, &hdr);           /* reads with explicit byte order, no struct punning */
    if (st != FW_OK) goto cleanup;
    st = fw_load(fd, &hdr, remaining_bytes(fd), &img, &len);
    if (st != FW_OK) goto cleanup;
    st = fw_verify_and_apply(img, len);   /* signature check before any flashing */

cleanup:
    free(img);
    if (fd >= 0 && close(fd) != 0 && st == FW_OK) st = FW_EIO;
    return st;
}
```

Notes:

- **Parse header fields with explicit byte order** (`b[0] | b[1]<<8 | ...` using `uint32_t` casts), not `*(uint32_t *)p`. Casting that way is a strict-aliasing violation and a misaligned access that faults on Cortex-M0.
- Document ownership in the header: "On `FW_OK`, `*out` is caller-owned and must be released with `free`."
- On the MCU, consider dropping `malloc` entirely. Stream records into a fixed, statically allocated staging buffer or straight into the inactive flash bank, which removes the allocation failure mode and fragmentation. Verify the image signature over the whole image before it's marked bootable.
- If the platform has no `open`/`close` (RTOS/FatFs), the same single-exit pattern applies to `f_open`/`f_close`.

## Verification on both targets

**Unit tests** (Unity/cmocka, built for host and, where possible, on-target or in QEMU). Each case should fail or crash on the old code:

| Case | Expected |
|---|---|
| `count=0x40000001, size=4` (wraps to 4) | `FW_ETOOBIG`, no allocation |
| `count=0xFFFFFFFF, size=0xFFFFFFFF` | `FW_ETOOBIG` (the 4096 cap rejects the size as `FW_EINVAL` first) |
| `size=0` or `count=0` | `FW_EINVAL` |
| total exactly `FW_MAX_IMAGE_BYTES` | `FW_OK` (boundary) |
| header claims 100 records, file has 10 | `FW_ETRUNC`, fd closed, nothing leaked |
| `malloc` fails (wrapper allocator returning `NULL` on the Nth call) | `FW_ENOMEM`, fd closed |
| `read` fails or short-reads on record k | error returned, buffer freed, fd closed |

Detect leaks with a counting allocator shim (`malloc` calls minus `free` calls == 0 after every test) and an fd check (the count of open fds, from `/proc/self/fd` on the host, is the same before and after). On the MCU, use the RTOS heap high-water mark and the filesystem's open-handle count.

**Dynamic analysis on the 64-bit host:**

```sh
cc -std=c99 -Wall -Wextra -Wconversion -Wsign-conversion -Werror \
   -fsanitize=address,undefined -fsanitize=unsigned-integer-overflow \
   -fno-sanitize-recover=all -g -O1 fw.c tests.c -o t && ./t
valgrind --leak-check=full --error-exitcode=1 ./t
```

`-fsanitize=unsigned-integer-overflow` (Clang) flags the *old* wrapping multiplication even though it isn't UB, which makes a good regression demonstration. Add a libFuzzer target over the whole header-plus-payload parser (using an in-memory read callback instead of an fd), run it for an agreed budget (for example 10 minutes in CI and longer nightly), and commit any crash inputs as regression tests.

**Exercise 32-bit behaviour on the host.** Build the same tests with `-m32` (or for `i686`/`armv7` under QEMU user mode) so `size_t` is 32 bits and the `SIZE_MAX`-dependent paths run. Then run the test suite on the real MCU build (or in Renode/QEMU for the Cortex-M board) with the production toolchain and flags, because `int`/`size_t` widths and the allocator differ there.

**Static analysis**: `gcc -fanalyzer` and clang-tidy (`bugprone-*`, `cert-*`, `clang-analyzer-unix.Malloc`) should report no leak on any path. MISRA tooling may also apply if the firmware is under a safety regime.

## Trade-offs and uncertainty

- The image-size cap (`FW_MAX_IMAGE_BYTES`) and the record-size cap are product decisions. Set them from the flash partition size. If they're too tight, future legitimate images will be rejected.
- `goto cleanup` is idiomatic C and the clearest way to get a single exit. Some coding standards (MISRA 15.1 advisory) discourage it. A deviation record or nested helper functions are the usual alternatives.
- Streaming into flash without `malloc` is more robust on the MCU but needs an A/B bank or rollback scheme, because a half-written image must never boot.
- The header struct layout, how `remaining_bytes` is obtained, and whether signature verification already exists are assumptions. Adapt the code to the actual format. Signature verification before flashing is essential regardless of these fixes.
