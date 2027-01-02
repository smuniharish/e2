# Fixing the firmware update parser: length overflow and leaks on error paths

## Diagnosis

```c
size_t total = hdr->count * hdr->record_size;   /* both uint32_t */
uint8_t *buf = malloc(total);
/* ... memcpy count records ... */
```

1. **The multiplication wraps before it reaches `size_t`, on both targets.** `uint32_t * uint32_t` is computed in 32-bit `unsigned int` arithmetic, and only the already-wrapped result is widened. So the 64-bit host is *not* safe. For example, `count = 0x10000`, `record_size = 0x10001` gives `total = 0x10000`. On the 32-bit MCU `size_t` is 32 bits anyway, so even a correct widening wouldn't help. Unsigned wrap is defined behaviour, which is why UBSan's default checks won't flag it. The harm comes next.
2. **A heap overflow follows.** The loop copies `count` records of `record_size` bytes into a buffer that is much smaller than that. This is attacker-controlled memory corruption in the update path, which is the path that decides what code runs next. It is a critical finding.
3. **The reads aren't bounded by the input.** Even without wrap, `total` can exceed the bytes actually present in the update image (over-read) or the device's RAM/flash slot (a `malloc` failure that may not be checked).
4. **Resources leak on failure paths.** Early `return`s skip `free(buf)` and `close(fd)`. On an MCU with a small heap and fd table, a few bad update attempts leave the device unable to retry, which bricks it in practice. On the host the leak is hidden by process exit.

## Fix 1: checked size arithmetic in C99

`<stdckdint.h>` is C23, so in C99 use a portable division check. Optionally use the GCC/Clang builtin where it's available.

```c
#include <stdint.h>
#include <stddef.h>

#define FW_MAX_RECORD_SIZE  4096u          /* from the update format spec */
#define FW_MAX_IMAGE_BYTES  (512u * 1024u) /* size of the target flash slot */

static int fw_checked_total(uint32_t count, uint32_t record_size, size_t *out)
{
    if (count == 0u || record_size == 0u || record_size > FW_MAX_RECORD_SIZE)
        return FW_EFORMAT;
    /* Do the multiply in size_t, after proving it cannot wrap on this target. */
    if ((size_t)count > SIZE_MAX / (size_t)record_size)
        return FW_EOVERFLOW;
    size_t total = (size_t)count * (size_t)record_size;
    if (total > FW_MAX_IMAGE_BYTES)
        return FW_ETOOBIG;
    *out = total;
    return FW_OK;
}
```

Then also check against the real input: `total <= payload_len`, where `payload_len` is the file size minus the header (from `fstat`, or the transport's declared length, which must itself be validated). Every `memcpy` destination offset is then `i * record_size`, with `i < count`, so it stays within `total` by construction. Keep the index in `size_t`, not `int`. If the header also carries a `struct record` layout, assert `record_size == sizeof(struct record)` (or `>=`, if the format allows trailing extension bytes) before casting. Better still, decode fields with `memcpy` to avoid alignment and aliasing problems.

## Fix 2: a single cleanup path

```c
int fw_load(const char *path, struct fw_image *out)
{
    int rc = FW_EIO;
    int fd = -1;
    uint8_t *buf = NULL;
    struct fw_header hdr;
    size_t total;

    fd = open(path, O_RDONLY);
    if (fd < 0) goto cleanup;

    if (read_full(fd, &hdr, sizeof hdr) != 0) { rc = FW_ETRUNC; goto cleanup; }
    fw_header_to_host(&hdr);                           /* endianness */
    if ((rc = fw_checked_total(hdr.count, hdr.record_size, &total)) != FW_OK) goto cleanup;
    if ((rc = fw_check_payload_len(fd, sizeof hdr, total)) != FW_OK) goto cleanup;

    buf = malloc(total);
    if (buf == NULL) { rc = FW_ENOMEM; goto cleanup; }

    for (size_t i = 0; i < hdr.count; i++) {
        if (read_full(fd, buf + i * hdr.record_size, hdr.record_size) != 0) {
            rc = FW_ETRUNC; goto cleanup;
        }
    }
    if ((rc = fw_verify_signature(buf, total, &hdr)) != FW_OK) goto cleanup;

    out->data = buf; out->len = total;
    buf = NULL;                                        /* ownership transferred */
    rc = FW_OK;

cleanup:
    free(buf);                                         /* free(NULL) is a no-op */
    if (fd >= 0 && close(fd) != 0 && rc == FW_OK) rc = FW_EIO;
    return rc;
}
```

`read_full` loops on short reads and on `EINTR`, and treats EOF before `n` bytes as truncation. Document in the header that the caller releases the image with `fw_image_free()`. Note that the signature or hash check must cover the header fields too. Otherwise an attacker can change `count` without invalidating the image.

**MCU consideration:** on the target, you could avoid the large `malloc` entirely. Stream each record through a fixed `static uint8_t rec[FW_MAX_RECORD_SIZE]` buffer into the flash slot, hashing as you go. That removes heap fragmentation and the `ENOMEM` path. The size checks stay the same.

## Build settings that keep this fixed

- `-std=c99 -Wall -Wextra -Wconversion -Wsign-conversion -Werror` on both targets. The conversion warnings catch the next `uint32_t * uint32_t` widened into `size_t`.
- Host CI: an ASan+UBSan job (`-fsanitize=address,undefined -fno-sanitize-recover=all`, plus `-fsanitize=unsigned-integer-overflow` with Clang to flag wraps in the parser's own translation unit), a valgrind memcheck job, and GCC `-fanalyzer` / clang-tidy `bugprone-*`, `cert-*` (which catch the leaked fd on early return).

## Verification on both targets

1. **Unit tests** (Unity/cmocka, same source for both targets), each expecting a specific error and no crash:
   - `count=0x100000, record_size=4096`: the old code computes `total == 0` on both targets. The new code returns `FW_EOVERFLOW` on 32-bit and `FW_ETOOBIG` on 64-bit. This is the wrap case, and it fails on the old code.
   - `count=0x10000, record_size=0x10001` (wraps to 64 KiB in the old code) returns `FW_EFORMAT` (record too large).
   - `count=UINT32_MAX, record_size=UINT32_MAX`, `record_size=0`, `count=0`.
   - `total` one byte larger than the payload returns `FW_ETRUNC`. Exactly equal to the payload returns `FW_OK`.
   - Truncation mid-record, and a header shorter than `sizeof hdr`.
   - `malloc` failure injected with a wrapper allocator returns `FW_ENOMEM`.
2. **Leak checks on every error path.** On the host, ASan/LSan and `valgrind --leak-check=full --error-exitcode=1`. Compare the open-fd count before and after each test (`/proc/self/fd` on Linux, or wrap `open`/`close` with counters). On the MCU, check heap high-water and free bytes plus the fd table before and after running all failure cases 1,000 times in a loop. Both must be unchanged.
3. **32-bit coverage without hardware:** build and run the suite with `-m32` (or `--target=arm-none-eabi` under QEMU), where `SIZE_MAX == 0xFFFFFFFF`. Add `_Static_assert`-style compile checks, or a C99 negative-array trick, that record the assumptions about `size_t` width per target. Then run the same suite on real hardware in HIL CI, because the vendor libc's `malloc` and `read` behaviour may differ.
4. **Fuzzing:** a libFuzzer target over an in-memory variant of the parser (`fw_parse(const uint8_t *, size_t, ...)`). Keep file I/O in a thin wrapper so the logic is fuzzable. Build it with ASan+UBSan on the host, once 64-bit and once with `-m32`. Run it for an agreed budget, and commit any crash inputs as regression tests.

## Trade-offs and uncertainty

- The hard limits (`FW_MAX_RECORD_SIZE`, `FW_MAX_IMAGE_BYTES`) must come from the format spec and the partition table. I've used placeholders. Too tight a limit rejects valid updates, so version it with the format.
- Adding `-Wconversion` to existing code may produce many warnings. Fix them in the parser first and baseline the rest.
- This fixes memory safety. It doesn't establish update *authenticity*. Confirm the signature check happens before any data is acted on, and that rollback protection exists. Because this is a security-critical boot path, I recommend an independent security review.
