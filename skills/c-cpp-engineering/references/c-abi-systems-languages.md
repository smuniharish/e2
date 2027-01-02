# C ABI systems languages: Zig, Nim, Crystal and D

Load this reference when a C or C++ codebase is built with, calls into, or is called from Zig, Nim, Crystal or D, or when choosing one of them against C, C++ or Rust. Versions checked on 2027-01-02: Zig 0.17.1 (LLVM and Clang 22.1.8), Nim 2.4.4, Crystal 1.22.3, DMD 2.114.0 (GDC and LDC are the GCC- and LLVM-based D compilers). Zig is pre-1.0 and breaks APIs between minor releases; pin the exact toolchain.

## Zig

### As a C and C++ cross-compiler
`zig cc` and `zig c++` are Clang front ends bundled with headers and libc sources for many targets, so one download cross-compiles C without a sysroot:
```sh
zig cc -target aarch64-linux-musl -O2 -o app main.c
zig cc -target x86_64-linux-gnu.2.28 -O2 -o app main.c      # pin the glibc symbol version floor
zig c++ -target x86_64-windows-gnu -o app.exe main.cpp
CC="zig cc -target aarch64-linux-musl" CXX="zig c++ -target aarch64-linux-musl" make
```
- Treat it as Clang 22 for diagnostics and flags; hardening flags from the core skill still apply, and sanitizers depend on target support.
- Pinning glibc with the `.2.28` suffix is a common reason teams adopt it; verify the result with `objdump -T app | grep GLIBC_` on the oldest supported distribution.
- Reproducibility: record the Zig version and the full target triple; `zig version` output belongs in build logs.

### build.zig
```zig
const std = @import("std");

pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});
    const lib = b.addLibrary(.{
        .name = "codec",
        .linkage = .static,
        .root_module = b.createModule(.{
            .root_source_file = b.path("src/codec.zig"),
            .target = target,
            .optimize = optimize,
            .link_libc = true,
        }),
    });
    lib.root_module.linkSystemLibrary("z", .{});
    b.installArtifact(lib);
}
```
`zig build -Dtarget=aarch64-linux-musl -Doptimize=safe` selects target and mode; `build.zig.zon` pins package dependencies by content hash (`zig fetch --save <url>`).

### Language points that matter at the boundary
- **Optimize modes**: Zig 0.17 renamed `Debug`, `ReleaseSafe`, `ReleaseFast` and `ReleaseSmall` to `debug`, `safe`, `fast` and `small` (`std.lang.Optimize`, `-Osafe`, `-Doptimize=safe`); the old names remain as deprecated declarations. `debug` and `safe` keep runtime safety checks (integer overflow, out-of-bounds indexing, null unwrap, `unreachable`, invalid casts) which panic; `fast` and `small` remove them and turn those cases into undefined behaviour. Ship libraries that take external input in `safe` unless measurements justify otherwise; `@setRuntimeSafety` adjusts a scope.
- **Allocators**: there is no global allocator; functions that allocate take `std.mem.Allocator`. Use `std.heap.SafeAllocator` in tests to detect leaks and double frees (0.17 replaced the now-deprecated `DebugAllocator` with it), `std.heap.c_allocator` when memory crosses into C code that will `free()` it, `ArenaAllocator` for request-scoped memory, and `FixedBufferAllocator` for bounded buffers.
- **Error unions**: `!T` returns either an error or a value; `try` propagates, `catch` handles, `errdefer` cleans up only on the error path. Errors cannot cross the C ABI: convert them to status codes in `export fn` wrappers.
- **comptime**: generic code and code generation run at compile time (`comptime T: type`); C callers see only concrete, exported instantiations.
- **C interop**: `extern fn` declares C functions, `export fn` and `callconv(.c)` define C-callable ones, `extern struct` gives C layout, `c_int`, `c_long` and friends match C types, `anyopaque` stands in for `void`, `[*c]T` is a C pointer, and `[*:0]const u8` is a NUL-terminated string. `@cImport` was removed in 0.17: generate bindings with the external translate-c package (`zig fetch --save git+https://codeberg.org/ziglang/translate-c#zig-0.17.x`; `std.Build.Step.TranslateC` is deprecated in 0.17), using the same `-target` and C flags as the real build. Macros with token pasting, `goto` and bitfields are not translated faithfully; hand-write those declarations.

```zig
export fn codec_decode(in: [*]const u8, in_len: usize, out: [*]u8, out_len: *usize) callconv(.c) c_int {
    const n = decode(in[0..in_len], out[0..out_len.*]) catch |err| return switch (err) {
        error.InvalidInput => -1,
        error.NoSpaceLeft => -2,
    };
    out_len.* = n;
    return 0;
}
```

## Nim
- Compiles to C, C++, Objective-C or JavaScript (`nim c`, `nim cpp`), so the C compiler and its flags remain part of the toolchain; pass hardening flags with `--passC` and `--passL`.
- **Memory management**: since Nim 2.0 the default is ORC, reference counting with a cycle collector; `--mm:arc` drops the cycle collector (deterministic, but cycles leak), and `--expandArc:procName` shows the inserted destructors and moves. Reference count operations are not atomic: do not share `ref` objects across threads without isolation (`Isolated[T]`, channels) or copying.
- **Exporting to C**: mark procs `{.exportc, cdecl.}` (add `dynlib` for shared libraries), build with `--app:staticlib` or `--app:lib` and `--noMain`, and make the C host call `NimMain()` once before any Nim code (rename it with `--nimMainPrefix` when linking several Nim libraries).
- **Importing C**: `{.importc, header: "zlib.h".}` on procs and `{.importc, bycopy.}` objects; `cstring` is a borrowed pointer, so copy into a Nim `string` before the C buffer is freed.
- **Passing memory to C**: a `ref` handed to C must be kept alive (`GC_ref`/`GC_unref`) or use manually allocated memory (`alloc`, `create`), and memory must be freed by the allocator that created it.
- **Checks**: `-d:release` keeps runtime checks (bounds, overflow, nil); `-d:danger` removes them. Keep checks on for code that parses external input.
- Exceptions must not propagate into C: wrap exported procs in `try ... except` and mark them `{.raises: [].}` so the compiler enforces it.

## Crystal
- Ruby-like syntax, static type inference, LLVM back end. C bindings use `lib` blocks:
```crystal
@[Link("z")]
lib LibZ
  fun crc32(crc : LibC::ULong, buf : UInt8*, len : LibC::UInt) : LibC::ULong
end
```
- **GC**: Crystal uses the Boehm-Demers-Weiser conservative collector (the build requirements list Boehm GC, and the compiler ships an embedded patched copy); `-Dgc_none` disables collection for special cases. The collector does not see memory owned by C: keep Crystal objects referenced from Crystal while C holds pointers to them.
- **Callbacks**: C function pointers passed from Crystal cannot be closures. Pass context through the C library's `void*` user-data argument using `Box.box(obj)` and recover it with `Box(T).unbox`, and keep the boxed object referenced (for example in a class variable) for as long as C may call back.
- **Fibres**: concurrency is cooperative fibres scheduled on an event loop; a blocking C call blocks every fibre on that thread. Parallelism is opt-in through execution contexts (`Fiber::ExecutionContext::Parallel` and `Concurrent`, in recent releases); C libraries must be thread-safe before you call them from parallel contexts.
- Exceptions must not unwind through C frames; rescue inside callbacks.

## D
- `extern (C)` declares and defines C-ABI functions; `extern (C++)` covers a subset of C++ mangling and classes. ImportC, a C compiler embedded in the D compilers, imports `.c` files or preprocessed headers directly, reducing hand-written bindings.
- **GC**: the D garbage collector scans D stacks, static data and GC heap; it does not scan memory allocated by C or stacks of threads not created through D, so a GC pointer stored only in C memory can be collected. Register it with `core.memory.GC.addRoot` or `addRange`, or keep a D reference. Use `toStringz` for NUL-terminated copies of D strings.
- **`-betterC`**: compiles D without the D runtime so it links like C. It removes the GC, `TypeInfo` and `ModuleInfo`, classes, exceptions, dynamic-array appends and associative arrays, `synchronized`, `core.thread` and static module constructors and destructors; structs, templates, slices, RAII, `scope(exit)`, compile-time function execution and `assert` (mapped to the C assert) remain. Use it for drop-in replacement of C modules or for embedding.
- Outside betterC, a C host must initialise the D runtime before calling D code that uses the GC or module constructors; `@nogc nothrow` on exported functions documents and enforces the boundary contract.
- Compilers: DMD compiles fastest (reference implementation); LDC and GDC give better optimisation and wider targets. Build with `dub`, which pins dependencies in `dub.selections.json`.

## C ABI and FFI pitfalls common to all four
| Pitfall | Consequence | Mitigation |
|---|---|---|
| Size of `long`, `wchar_t`, `bool` and enums differs by platform (LP64 vs LLP64) | Corrupted arguments on Windows | Use the language's C type aliases (`c_long`, `LibC::Long`, `core.stdc.config.c_long`) or fixed-width types |
| Struct layout, padding and packing assumptions | Misread fields | Use C-layout declarations (`extern struct`, `{.bycopy.}`, `lib` structs, `extern (C) struct`) and assert `sizeof`/`offsetof` in tests on each target |
| Allocator mismatch | Heap corruption when one side frees the other's memory | The allocating side provides the matching free function; never `free()` GC or arena memory |
| GC or reference counting not seeing C-held pointers | Use after free | Root or pin the object for the C lifetime |
| Exceptions, panics or error unions crossing the boundary | Undefined behaviour or abort | Catch at every exported function and return status codes |
| Foreign threads calling in | Crashes in runtime or GC | Register threads with the runtime or restrict callbacks to runtime-owned threads |
| Runtime initialisation (`NimMain`, D runtime) skipped | Crashes on first allocation | Document and test an init entry point |
| Strings | Missing terminator, lifetime errors | Pass pointer plus length where the C API allows; copy on receipt |
| Calling conventions and variadics | Stack corruption on 32-bit Windows, wrong varargs promotion | Declare the convention explicitly; avoid variadic exports |
| Symbol names and visibility | Link errors, clashes | Prefix exported symbols, control visibility, check with `nm -D` or `dumpbin /exports` |

Verify every boundary with tests built under AddressSanitizer and UndefinedBehaviorSanitizer on the C side (where the toolchain supports it), plus a fuzz target for any exported parser, per the core skill.

## Choosing
| Need | Prefer | Why not the others |
|---|---|---|
| Existing large C or C++ code base, maximum portability and tooling | C or C++ | Other languages add a second toolchain and runtime to review |
| Memory safety enforced at compile time for new components, strong ecosystem | Rust | Zig, Nim, Crystal and D rely on runtime checks, GC or discipline |
| Cross-compiling C with pinned glibc or musl, or gradually replacing C files | Zig (`zig cc`, then Zig modules) | Pre-1.0 churn must be acceptable |
| High-level productivity compiling through C, deterministic memory with ORC | Nim | Smaller ecosystem; generated C is harder to audit |
| Ruby-like services with native speed on Linux and macOS | Crystal | GC and fibre runtime make embedding into C hosts awkward |
| C++-like power with a GC, or a C replacement via betterC | D | Smaller community; betterC loses much of the library |

Record the chosen compiler version, memory-management mode and safety-check settings in the build, and escalate to the security review process when any of them turn off runtime checks for code that handles untrusted input.
