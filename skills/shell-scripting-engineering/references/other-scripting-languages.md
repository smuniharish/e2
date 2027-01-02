# Other scripting languages: Perl, Lua and Tcl

Load this reference when a task involves Perl scripts, Lua as a standalone or embedded language, or Tcl (including Expect and Tk-based tooling). Versions checked on 2027-01-02: Perl 5.44.0 is the latest stable Perl 5; Lua 5.5 was released on 22 December 2025 and Lua 5.4 remains widely embedded; LuaJIT's production branch is v2.1 (rolling releases, Lua 5.1 compatible); LuaRocks 3.13.0; Tcl 9.1.0 and 9.0.5 are current, with 8.6.19 as the legacy line.

## Perl

### Baseline pragmas
```perl
#!/usr/bin/env perl
use v5.36;          # enables strict, warnings, say and signatures
use autodie;        # open, close, unlink and friends die on failure
use Getopt::Long qw(GetOptions);

GetOptions('dry-run' => \my $dry_run, 'dir=s' => \my $dir) or die "usage: $0 --dir DIR [--dry-run]\n";
die "not a directory: $dir\n" unless defined $dir && -d $dir;
```
- `use VERSION` with 5.12 or later enables `strict`; 5.35.0 or later also enables `warnings`; later bundles import more (5.39.0 imports `builtin` functions). Without a version line write `use strict; use warnings;` explicitly.
- Under `strict`, undeclared variables, symbolic references and barewords are compile or run-time errors; treat `warnings` output as a defect in CI (`use warnings FATAL => 'all'` in tests if the codebase tolerates it).
- Check every system call that `autodie` does not cover; `$!` holds the OS error and `$@` the last `eval` error (or use `Try::Tiny` or the `try`/`catch` feature on newer Perls).

### Running commands without a shell
```perl
system('tar', '-czf', $archive, '--', @files) == 0
    or die "tar failed: exit " . ($? >> 8) . "\n";
open(my $fh, '-|', 'git', 'log', '--format=%H', $range) or die "git: $!";
```
- `system LIST`, `exec LIST` and the list form of piped `open` bypass `/bin/sh`; the single-string forms and backticks pass input to the shell and are injection points.
- Always use three-argument `open` (`open my $fh, '<', $path`); two-argument `open` interprets mode characters in the file name.

### Taint mode
`perl -T` (or `#!/usr/bin/perl -T`) marks all external input (arguments, environment, file and socket reads) as tainted and refuses to use it in commands that affect the outside world (`system`, `exec`, backticks, `open` for writing, `unlink`, `eval` of strings) until it is laundered. perlsec recommends it for programs run on behalf of someone else, such as setuid programs, CGI and servers. Launder only through a regex capture that matches an allow-list:
```perl
my ($name) = $ARGV[0] =~ /\A([A-Za-z0-9._-]{1,64})\z/ or die "bad name\n";
$ENV{PATH} = '/usr/bin:/bin';
delete @ENV{qw(IFS CDPATH ENV BASH_ENV)};
```
Laundering with `/(.*)/` defeats the mechanism. Taint mode is a tripwire for unchecked data flow, not a sandbox; some distribution builds of Perl are compiled without taint support, so check `perl -V` for the `SILENT_NO_TAINT_SUPPORT` or `NO_TAINT_SUPPORT` options before relying on it.

### Dependencies and tooling
- CPAN is the module archive; `cpanm` (App::cpanminus) installs modules with minimal configuration; `local::lib` installs into a user directory instead of the system Perl.
- Carton pins dependencies per project: declare them in `cpanfile`, run `carton install` to produce `cpanfile.snapshot` (commit it), deploy with `carton install --deployment`, and run with `carton exec perl script.pl`.
- Do not install CPAN modules into the operating system Perl used by system tools; use a separate Perl (perlbrew, plenv or a container) or `local::lib`.
- Tooling: `perl -c` for syntax, Perl::Critic (`perlcritic --severity 3`) for policy linting, Perl::Tidy for formatting, `prove -lr t/` with Test::More for tests, Devel::NYTProf for profiling, Devel::Cover for coverage.

## Lua

### Versions and compatibility
| Line | Use |
|---|---|
| Lua 5.5 | New projects on PUC-Rio Lua: adds global declarations, named vararg tables, read-only for-loop variables, `table.create` and incremental major collections, with more compact arrays |
| Lua 5.4 | Most current embedders; integer subtype, `<const>` and `<close>` (to-be-closed) locals, generational GC mode |
| LuaJIT 2.1 | Performance-sensitive embedding (OpenResty, games); Lua 5.1 language plus selected 5.2 features and the FFI library; no rolling tarballs, so pin a git commit |
| Luau, other dialects | Host-specific; follow the host's documentation |

Each Lua x.y release is a separate ABI: C modules and precompiled bytecode must be rebuilt for the exact version, and `luac` output is not portable between versions. Record the target version in `rockspec` dependencies (`"lua >= 5.4, < 5.6"`).

### Packages and tooling
- LuaRocks installs rocks described by `.rockspec` files; use a per-project tree (`luarocks --tree lua_modules install <rock> <version>` or `luarocks init`) and pin versions.
- Lint with `luacheck`, format with StyLua, test with busted, and check types with the Lua Language Server annotations where the team uses them.
- Declare locals (`local x`) everywhere; accidental globals are the most common Lua bug, and in Lua 5.5 a chunk that starts with a global declaration such as `global none` can refer only to declared names, so typos become compile errors. The check is syntactic only (`_ENV.X` still works), so it is not a sandbox.

### Sandboxing embedded Lua
Lua has no built-in security boundary; a sandbox is the environment you construct.
```lua
local SAFE = {
  print = print, pairs = pairs, ipairs = ipairs, tostring = tostring, tonumber = tonumber,
  type = type, select = select, error = error, pcall = pcall,
  string = { format = string.format, sub = string.sub, upper = string.upper, find = string.find },
  math = { floor = math.floor, max = math.max, min = math.min, abs = math.abs },
  table = { insert = table.insert, concat = table.concat, sort = table.sort },
}
local function run_untrusted(src)
  local env = setmetatable({}, { __index = SAFE })
  local chunk, err = load(src, "=plugin", "t", env)   -- text only: crafted bytecode can crash the VM
  if not chunk then return nil, err end
  return pcall(chunk)
end
```
- Load untrusted code with mode `"t"`; the Lua manual warns that maliciously crafted binary chunks can crash the interpreter.
- Exclude `os`, `io`, `debug`, `load`, `loadfile`, `dofile`, `require`, `package`, `collectgarbage`, `string.dump` and `rawset`/`setmetatable` on shared tables; copy library tables instead of sharing them so plugins cannot modify the host's copies (strings share a metatable, so do not expose `getmetatable`). Method calls such as `s:rep(n)` still reach the host's full `string` table through that shared metatable, so remove or wrap entries such as `string.dump` and `string.rep` in the host, or rely on the memory budget below.
- Bound CPU with `lua_sethook` using a count hook in the host, and memory with a custom `lua_Alloc` that enforces a budget; a pure-Lua sandbox cannot stop `while true do end` without a hook.
- In C, call into Lua with `lua_pcall` (never unprotected `lua_call` on untrusted code), and check the stack with `luaL_checkstack`.
- With LuaJIT, the FFI library gives unrestricted memory access; never expose `require("ffi")` or `jit` to untrusted code.
- For strong isolation run untrusted scripts in a separate process or `lua_State` per tenant, with OS-level limits.

## Tcl

### Versions and basics
Tcl 9.0 (2024) and 9.1 bring 64-bit sizes, full Unicode and zipfs; Tcl 8.6 is the legacy line still found in older Expect and Tk installations. Extensions built for 8.6 must be rebuilt, and some were not ported, so confirm extension availability before upgrading. `package require Tcl 9.0-` in scripts states the minimum version.

- Everything is a string and every command is a list of words; quoting bugs come from building scripts with string concatenation. Use `list` to build commands and `{*}` to expand argument lists:
```tcl
set cmd [list exec tar -czf $archive -- {*}$files]
{*}$cmd
```
- `exec` does not invoke a shell, but it interprets `<`, `>`, `|` and `2>` in its arguments; `--` directly after `exec` only ends `exec`'s own switches and does not stop that, so validate file names that could start with those characters or prefix relative names with `./`.
- Never `eval` or `uplevel` strings assembled from input; use `list` and `apply`.
- Errors: `catch` and `try ... on error {msg opts} ... finally` (8.6+); return structured errors with `return -code error -errorcode {APP NOTFOUND} "message"`.
- Test with `tcltest`; package with `pkgIndex.tcl` or Tcl modules (`.tm`). Many projects consume Tcl packages through the operating system, ActiveState-style distributions or vendored sources rather than a central registry; record exact versions.

### Safe interpreters
```tcl
set slave [::safe::interpCreate -accessPath [list $pluginDir] -nested 0]
interp limit $slave command -value 100000
interp limit $slave time -seconds [expr {[clock seconds] + 5}]
interp alias $slave log {} ::app::logFromPlugin
try {
    interp eval $slave [list source [file join $pluginDir plugin.tcl]]
} finally {
    ::safe::interpDelete $slave
}
```
- `interp create -safe` hides commands that touch files, sockets, processes and the environment; the Safe Base (`::safe::interpCreate`) adds controlled aliases for `source`, `load`, `file`, `encoding` and `exit` restricted to an access path, with `-statics` and `-nested` controlling static package loading and nested interpreters.
- A safe interpreter cannot invoke its own hidden commands; the host exposes capabilities with `interp alias` to host procedures that validate every argument. An alias is a trust boundary: treat its arguments as untrusted input.
- `interp limit` bounds the command count and wall-clock time (the time limit is an absolute `clock seconds` value); memory is not limited, so run hostile code in a separate process when memory exhaustion matters.
- `interp hide` and `interp expose` adjust the command set; expose nothing that reaches `exec`, `open`, `socket` or `load` of arbitrary libraries.

## Choosing between them
| Situation | Prefer |
|---|---|
| Text processing beyond AWK on hosts that already ship Perl | Perl with `use v5.36`, or Python if the team maintains Python |
| Plugin or configuration language inside a C/C++ host | Lua 5.4 or 5.5, or LuaJIT where the FFI and JIT are required and the 5.1 language is acceptable |
| Existing Expect automation, EDA tools or Tk interfaces | Tcl, on 9.x where extensions allow |
| New general automation with no host constraint | Python, Go or PowerShell per the main skill's decision table |
