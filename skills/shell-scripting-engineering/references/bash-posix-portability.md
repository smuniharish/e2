# Bash, POSIX sh and portability

Load this reference when writing or reviewing sh, Bash, zsh or fish scripts, porting them across GNU, BSD/macOS and BusyBox userlands, or setting up ShellCheck, shfmt and bats-core. Versions noted were checked on 2027-01-02: Bash 5.3, POSIX.1-2024 (Issue 8), ShellCheck 0.12.0, shfmt 3.15.0, bats-core 1.14.0.

## Shells you will meet
| Shell | Where it is `/bin/sh` or default | Notes |
|---|---|---|
| dash | Debian and Ubuntu `/bin/sh` | Close to POSIX; no arrays, no `[[ ]]`, no `local` portability guarantee (dash supports `local` but POSIX does not define it) |
| BusyBox ash | Alpine and many minimal images | Small; some Bash extensions present, many absent; applets replace coreutils |
| Bash 3.2 | Stock `/bin/bash` on macOS | No associative arrays, no `mapfile`, no `${var,,}`; install a newer Bash or stay within 3.2 |
| Bash 5.x | Most Linux distributions | 5.3 adds `${ cmd; }` command substitution without forking and `GLOBSORT` |
| zsh | Default interactive shell on macOS | Not sh-compatible by default; `emulate -L sh` inside functions if needed |
| fish | Opt-in interactive shell | Not POSIX; keep automation in sh, Bash or PowerShell |

Bash started as `sh` enables POSIX mode but still accepts most extensions, so "works with `bash script.sh` and `sh` on my Mac" proves nothing about dash. Test POSIX claims with `dash -n` (syntax), `dash script`, and `busybox sh script`; ShellCheck with `#!/bin/sh` flags many bashisms (SC3xxx codes).

## errexit in detail
POSIX and Bash both exempt these from `set -e`:
- The condition of `if`, `elif`, `while` and `until`.
- Any command in an `&&` or `||` list except the one after the final operator.
- A pipeline prefixed with `!`.
- Anything inside a function or compound command that is itself being tested by one of the above, so `if deploy; then` disables errexit for the whole of `deploy`.

Command substitution is a subshell: `out=$(false; echo ok)` keeps going inside the subshell, and the assignment's status is that of the substitution, whereas `local out=$(false)` and `export out=$(false)` return the status of `local` or `export`, masking the failure (ShellCheck SC2155). Declare first, then assign:

```bash
local out
out=$(build_manifest) || return
```

Bash's `inherit_errexit` (`shopt -s inherit_errexit`, Bash 4.4+) makes command substitutions inherit `set -e`; it is Bash-only.

### pipefail
`set -o pipefail` is in POSIX.1-2024 and long supported by Bash, zsh and BusyBox ash; older dash releases lack it, so guard it when supporting old images:

```sh
# shellcheck disable=SC3040  # pipefail is POSIX.1-2024 but absent in older dash
(set -o pipefail 2>/dev/null) && set -o pipefail
```

ShellCheck 0.12.0 recognises pipefail as POSIX.1-2024 for SC3040 and adds SC2337, which warns that `grep -q` in a pipeline under pipefail can make the writer fail with SIGPIPE. Prefer `grep -c` with a comparison, or read the whole input first:

```bash
if ! kubectl get pods -o name | grep -q '^pod/api-'; then ...   # may report false failure under pipefail
count=$(kubectl get pods -o name | grep -c '^pod/api-' || true)
```

## Quoting, arrays and arguments
- Quote every `$var`, `$(cmd)` and `"$@"`. Unquoted `$*` and `$@` split and glob; `"$*"` joins with the first character of `IFS`.
- Build argument lists in Bash arrays, not strings: `args=(--retries 3); [[ $v ]] && args+=(--verbose); tool "${args[@]}"`.
- In POSIX sh, the positional parameters are the only array: `set -- "$@" --verbose`.
- Use `printf '%s\n' "$x"` rather than `echo "$x"`; `echo` interprets `-n`, `-e` and backslashes differently across shells.
- `read -r` stops backslash processing; `IFS= read -r line` preserves leading and trailing whitespace. Add `|| [ -n "$line" ]` to keep a final line without a newline.
- Globs that match nothing stay literal in sh and Bash (unless `nullglob`) but are an error in zsh; test with `[ -e "$f" ] || continue`.
- Use `find ... -print0 | xargs -0` or `find ... -exec cmd {} +`; never parse `ls`.

## Traps and cleanup
```bash
cleanup() {
  status=$?
  rm -rf -- "${workdir:-}"
  exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
workdir=$(mktemp -d "${TMPDIR:-/tmp}/build.XXXXXXXX")
```
- Registering `EXIT` and making `INT`/`TERM` call `exit` gives one cleanup path with the conventional 128+signal status.
- Traps are reset in subshells (except that `$(...)` and `( )` inherit ignored signals); a cleanup registered in the parent does not run when a subshell exits.
- `ERR` traps (Bash) need `set -E` (`errtrace`) to fire inside functions; they obey the same exemptions as errexit.
- In POSIX sh `mktemp` is not specified but is present in GNU coreutils, BSD and BusyBox; always pass a template with at least six `X` for portability, and `-d` for directories.

## Subshell pitfalls
```bash
n=0
printf '%s\n' a b c | while IFS= read -r _; do n=$((n+1)); done
echo "$n"            # 0 in Bash and dash: the loop ran in a subshell
n=0
while IFS= read -r _; do n=$((n+1)); done < <(printf '%s\n' a b c)
echo "$n"            # 3 (Bash process substitution)
```
zsh and ksh run the last pipeline element in the current shell, so the first form prints 3 there; that difference is a common source of "works on my Mac" bugs. `cd` inside `( )` is a useful isolation tool for the same reason.

## GNU, BSD and BusyBox differences
| Task | GNU | BSD/macOS | Portable approach |
|---|---|---|---|
| In-place edit | `sed -i 's/a/b/' f` | `sed -i '' 's/a/b/' f` | `sed 's/a/b/' f > "$tmp" && mv -- "$tmp" f` |
| Extended regex | `sed -E` (also `-r`) | `sed -E` | `sed -E`; POSIX.1-2024 specifies `-E` |
| File mtime | `stat -c %Y f` | `stat -f %m f` | `find f -newer ref`, or detect the flavour once |
| Resolve path | `readlink -f` | `realpath` (recent macOS) | `cd -P -- "$(dirname -- "$0")" && pwd -P` |
| Date arithmetic | `date -d '1 day ago'` | `date -v-1d` | Compute in AWK or a real language |
| Base64 decode | `base64 -d` | `base64 -D` (older) or `-d` | Test both or use `openssl base64 -d` |
| `grep -P` | PCRE | absent | `grep -E` or AWK |
| `xargs -r` | skip empty input | default behaviour | `find -exec ... {} +` |

BusyBox applets often accept only a subset of options; check `busybox <applet> --help` in the target image. Detect flavours with capability checks (`sed --version >/dev/null 2>&1`) rather than `uname`.

## AWK and sed idioms
```sh
awk -F: '$3 >= 1000 { print $1 }' /etc/passwd          # fields by separator
awk '{ s += $2 } END { printf "%.2f\n", s }' data.txt  # sum a column
awk -v min="$min" '$2 > min' data.txt                  # pass shell values safely
awk 'NR == FNR { seen[$1]; next } !($1 in seen)' a b   # lines of b not keyed in a
sed -n '/^BEGIN/,/^END/p' file                         # print a range
sed 's|/old/path|/new/path|g' file                     # alternate delimiter
```
- Never splice shell variables into an AWK or sed program; use `awk -v` or `ENVIRON["NAME"]`, and escape sed replacement metacharacters (`&`, `\` and the delimiter) or switch to AWK.
- `gawk` extensions (`gensub`, `strftime`, `--csv` in gawk 5.3+) are not in mawk, BusyBox awk or BSD awk (onetrue awk). Stay within POSIX AWK unless the image pins gawk.
- For JSON use `jq` with `--arg`/`--argjson`, never sed.

## zsh and fish specifics
- zsh: unquoted `$var` is not split (set `SH_WORD_SPLIT` or use `${=var}`), arrays start at 1 unless `KSH_ARRAYS`, unmatched globs error (`NOMATCH`); `emulate -L sh` or `emulate -L bash`-like options inside a function narrow differences. `zsh -n` checks syntax; ShellCheck does not support zsh.
- fish: variables are lists, `set -gx PATH $PATH ~/bin`, `$status` replaces `$?`, `and`/`or`/`not` and `&&`/`||` (since 3.0) chain commands, `function ... end` blocks, and no here-documents. `fish --no-execute` checks syntax, `fish_indent` formats.
- Keep shared automation out of zsh and fish; use them for user configuration only.

## ShellCheck, shfmt and bats-core
- `shellcheck -x` follows `source` statements; `-s sh|bash|dash|ksh|busybox` sets the dialect when there is no shebang; `-S warning` sets minimum severity. ShellCheck 0.12.0 adds `--extended-analysis=local` and reads `shellcheck.*` keys from `.editorconfig`.
- Suppress per line: `# shellcheck disable=SC2086  # word splitting intended for flag list`. Project settings go in `.shellcheckrc`.
- `shfmt -d` shows a diff, `-w` writes, `-i 2` indents with two spaces, `-ci` indents switch cases, `-ln bash|posix|mksh|bats|zsh` sets the dialect; shfmt 3.15.0 adds `-bl` (`--block-next-line`) and reads the dialect from `.editorconfig`.
- bats-core runs `@test` blocks; `run` captures `$status` and `$output`, and bats-core 1.14.0 adds `run --errexit`. Use `setup` and `teardown` with `BATS_TEST_TMPDIR`:

```bash
#!/usr/bin/env bats
setup() { PATH="$BATS_TEST_DIRNAME/stubs:$PATH"; }

@test "rejects a non-numeric port" {
  APP_PORT=abc run ./entrypoint.sh
  [ "$status" -eq 2 ]
  [[ $output == *"must be numeric"* ]]
}

@test "handles names with spaces" {
  touch "$BATS_TEST_TMPDIR/a b.log"
  run ./archive.sh --dry-run "$BATS_TEST_TMPDIR" out.tgz
  [ "$status" -eq 0 ]
}
```
Stub external commands by putting fake executables first on `PATH` rather than calling real services.
