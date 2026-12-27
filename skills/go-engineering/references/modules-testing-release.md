# Modules, testing and release

Freshness: checked against the Go release notes (1.21 to 1.27), the Go toolchains page and the Go vulnerability management documentation; last reviewed 2026-12.

## 1. go.mod anatomy
```text
module example.com/billing

go 1.26.0          // minimum language and toolchain version; selects GODEBUG defaults

toolchain go1.27.5 // preferred toolchain when working in this module (main module only)

godebug (          // Go 1.23+: pin a GODEBUG setting for this main module
	tracebacklabels=0
)

require (
	golang.org/x/sync v0.12.0
	github.com/acme/money v1.4.2
)

require github.com/acme/internal-dep v0.3.1 // indirect

tool golang.org/x/tools/cmd/stringer   // Go 1.24+: tracked executable dependency, run with `go tool stringer`

replace github.com/acme/money => ../money   // main module only; never publish a library relying on it

exclude github.com/acme/money v1.4.0

retract v1.2.0 // accidentally published; tells consumers not to use it
```
Versions in the example are illustrative; take real versions from `go list -m -u all`.

Rules that matter in reviews:
- For `go 1.17` and later, `go.mod` lists every module providing packages to the main module (direct and `// indirect`), enabling module graph pruning; do not hand-delete indirect lines, run `go mod tidy`.
- Builds use `-mod=readonly` by default: they fail instead of silently editing `go.mod`. CI must never need `go get` to build.
- `replace` and `exclude` in dependencies are ignored; a library cannot force its consumers' versions except through `require` minimums.
- A `go` line raise is a breaking change for consumers on older toolchains (with `GOTOOLCHAIN=local` they cannot build). Libraries should keep the `go` line at the oldest version they genuinely need; since Go 1.26, `go mod init` writes `go 1.(N-1).0` to encourage this.
- Since Go 1.21, `go` lines normally name a specific release such as `1.21.0` (a bare `1.21` is a language version that sorts before `1.21rc1`); `go get go@1.26.0` and `go get toolchain@go1.27.5` edit the lines safely.

## 2. Minimal Version Selection in practice
MVS computes the build list by taking, for each module path, the maximum of all minimum versions required in the reachable graph. Consequences:
- Upgrading one dependency can raise transitive versions; review `go mod graph` diffs in the pull request.
- There is no "latest" drift: builds are repeatable without a lock file because `go.mod` plus `go.sum` fully determine versions.
- To force a transitive upgrade for a security fix, add or raise a direct `require` (`go get example.com/lib@v1.8.3`) and run `go mod tidy`.
- To understand why a version is selected: `go mod why -m example.com/lib`, `go mod graph | grep example.com/lib@`.

Major versions: `v2+` modules have a `/vN` suffix in the module path (`example.com/lib/v2`); importing both v1 and v2 is legal and they are distinct modules.

## 3. Proxies, checksums and private modules
| Variable | Default | Purpose |
|---|---|---|
| `GOPROXY` | `https://proxy.golang.org,direct` | Ordered module sources; `off` forbids downloads |
| `GOSUMDB` | `sum.golang.org` | Transparency log that authenticates `go.sum` entries for new module versions |
| `GOPRIVATE` | empty | Glob of private module paths; sets defaults for `GONOPROXY` and `GONOSUMDB` |
| `GOTOOLCHAIN` | `auto` | `local` forbids toolchain downloads; `go1.27.5` forces a version |
| `GOFLAGS` | empty | Default flags such as `-mod=vendor` |
| `GOAUTH` | (see `go help goauth`) | Go 1.24+: credentials for private module fetches |

Corporate setup: `GOPROXY=https://goproxy.corp.example,direct`, `GOPRIVATE=*.corp.example`. Do not use `GOINSECURE` or `GOSUMDB=off` to work around private modules; scope the exemption with `GOPRIVATE`.

`go mod verify` checks that the module cache matches `go.sum`; run it in CI. A `go.sum` mismatch (`SECURITY ERROR ... checksum mismatch`) means the content for a version changed upstream or locally; investigate before proceeding and never "fix" it by deleting `go.sum` lines.

## 4. Vendoring
```text
go mod vendor           # writes vendor/ and vendor/modules.txt
go build ./...          # uses vendor automatically when vendor/ exists and go line >= 1.14
go build -mod=mod ./... # bypass vendor temporarily (for example to test an upgrade)
```
Choose vendoring for hermetic or air-gapped builds and source-level review requirements; accept larger diffs. With workspaces (`go.work`), use `go work vendor` (Go 1.22+).

## 5. Vulnerability scanning with govulncheck
```text
go run golang.org/x/vuln/cmd/govulncheck@latest ./...                 # source mode: call-graph reachability
go run golang.org/x/vuln/cmd/govulncheck@latest -mode=binary bin/app  # scan a built artifact
go run golang.org/x/vuln/cmd/govulncheck@latest -show verbose ./...   # include imported-but-not-called findings
go run golang.org/x/vuln/cmd/govulncheck@latest -format json ./... > vuln.json
```
Triage procedure:
1. Findings are grouped as called symbols (reachable), imported packages, and required modules. Reachable findings block release.
2. For each finding note the OSV ID (`GO-YYYY-NNNN`), the fixed version and whether the vulnerable module is the standard library (fix by upgrading the toolchain: bump the `toolchain` line or the build image) or a module (fix with `go get module@fixed` then `go mod tidy`).
3. Rerun govulncheck and the test suite after the upgrade.
4. Non-reachable findings are tracked, not ignored: reachability can change with the next code change.
5. Scan release binaries too, since the binary embeds the toolchain version actually used.

The Go vulnerability database is curated by the Go security team and published in OSV format; absence of a finding is not proof of safety.

## 6. Tests
Table-driven test with subtests:
```go
func TestParseAmount(t *testing.T) {
	tests := []struct {
		name    string
		in      string
		want    int64
		wantErr error
	}{
		{"whole", "12", 1200, nil},
		{"cents", "12.34", 1234, nil},
		{"empty", "", 0, ErrEmpty},
		{"too many decimals", "1.234", 0, ErrPrecision},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			t.Parallel() // safe from Go 1.22: tt is per-iteration
			got, err := ParseAmount(tt.in)
			if !errors.Is(err, tt.wantErr) {
				t.Fatalf("err = %v, want %v", err, tt.wantErr)
			}
			if got != tt.want {
				t.Fatalf("got %d, want %d", got, tt.want)
			}
		})
	}
}
```
Helpers: `t.Helper()`, `t.Cleanup()`, `t.TempDir()`, `t.Setenv()` (not with `t.Parallel`), `t.Context()` (Go 1.24+) for a context cancelled at test end. Golden files live in `testdata/` (ignored by the build).

Native fuzzing (since Go 1.18):
```go
func FuzzParseAmount(f *testing.F) {
	for _, s := range []string{"0", "12.34", "-1", "1e9"} {
		f.Add(s)
	}
	f.Fuzz(func(t *testing.T, s string) {
		v, err := ParseAmount(s)
		if err != nil {
			return
		}
		if back := FormatAmount(v); back != Normalise(s) { // round-trip property
			t.Fatalf("round trip %q -> %d -> %q", s, v, back)
		}
	})
}
```
```text
go test -run '^$' -fuzz '^FuzzParseAmount$' -fuzztime 5m ./money
```
Failing inputs are written to `testdata/fuzz/FuzzParseAmount/` and replayed by plain `go test`; commit them. Only one package can be fuzzed per `go test -fuzz` invocation.

Benchmarks (`b.Loop` since Go 1.24 keeps setup out of the timing and prevents the loop body from being optimised away):
```go
func BenchmarkEncode(b *testing.B) {
	msg := sampleMessage()
	b.ReportAllocs()
	for b.Loop() {
		_, _ = Encode(msg)
	}
}
```
```text
go test -run '^$' -bench '^BenchmarkEncode$' -count 10 ./codec > old.txt   # on the base commit
go test -run '^$' -bench '^BenchmarkEncode$' -count 10 ./codec > new.txt   # on the change
go run golang.org/x/perf/cmd/benchstat@latest old.txt new.txt
```
Run on a quiet machine with the same `GOMAXPROCS`; treat differences benchstat marks as not significant (`~`) as noise.

Coverage: `go test -coverprofile=cover.out ./... && go tool cover -func=cover.out`; integration coverage of binaries uses `go build -cover` and `GOCOVERDIR`.

## 7. Reproducible static builds
```text
export CGO_ENABLED=0 GOOS=linux GOARCH=arm64 GOFLAGS=-trimpath
go build -ldflags='-s -w' -o dist/app ./cmd/app
sha256sum dist/app
go version -m dist/app
```
- `CGO_ENABLED=0` yields a statically linked binary without libc dependency (pure-Go `net` resolver and `os/user`). Packages that require cgo fail to build, which is a useful signal.
- `-trimpath` removes local file system paths, which otherwise differ between machines.
- Since Go 1.24 the main module version is stamped from the VCS tag or commit, with `+dirty` for uncommitted changes; build from a clean checkout. Use `-buildvcs=false` only when VCS metadata is unavailable and record the version another way.
- `-ldflags='-s -w'` strips symbol and DWARF tables, reducing size but also stack-symbolisation by external tools; keep an unstripped copy if you need it for post-mortem analysis.
- PGO: commit `default.pgo` (a representative CPU profile) in the main package directory; it is used by default since Go 1.21 and becomes part of the build input.
- Verify reproducibility: build twice in clean environments (different directories, same toolchain version, same env) and compare hashes. Differences usually come from cgo (C compiler version, libc), VCS state, embedded timestamps from `-ldflags -X` values, or a different toolchain chosen by `GOTOOLCHAIN`.

Container image:
```dockerfile
FROM golang:1.27 AS build          # pin by digest in production
WORKDIR /src
COPY go.mod go.sum ./
RUN go mod download && go mod verify
COPY . .
RUN CGO_ENABLED=0 go build -trimpath -ldflags='-s -w' -o /out/app ./cmd/app

FROM gcr.io/distroless/static-debian12:nonroot
COPY --from=build /out/app /app
USER nonroot:nonroot
ENTRYPOINT ["/app"]
```
For cgo binaries use a base image with the matching libc (for example a distroless `base` variant) and record the C toolchain version.

## 8. Upgrading the Go version
1. Read every release note between current and target; list runtime default changes and GODEBUG settings affected.
2. Raise the `toolchain` line first (builds with the new compiler while keeping language semantics and GODEBUG defaults of the `go` line); run the full test suite with `-race` and benchmarks.
3. Raise the `go` line separately; this changes language semantics (for example loop variables at 1.22) and GODEBUG defaults. Use `go fix` and `go vet` (the `stdversion` analyzer runs in `go test` from Go 1.27) to catch API use newer than the `go` line.
4. If a behaviour change breaks production, pin the old behaviour temporarily with a `godebug` line and file a task to remove it before the setting is retired.
