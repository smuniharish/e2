# Go Engineering: key concepts, implementation patterns, troubleshooting

Detail moved out of [SKILL.md](../SKILL.md) so the skill stays small enough to load in full. Read it when the task needs it.

## Key concepts

- **Scheduler (G/M/P)**: goroutines (G) run on OS threads (M) that must hold a processor (P). `GOMAXPROCS` sets the number of Ps, so it bounds Go code executing in parallel; threads blocked in syscalls or cgo hand off their P. Goroutine stacks start small and grow by copying.
- **GOMAXPROCS defaults**: before Go 1.25 the default is the number of logical CPUs at startup, which in a CPU-limited container can exceed the quota and cause throttling. Since Go 1.25, on Linux the default also respects the cgroup CPU bandwidth limit (not CPU requests) and the runtime updates it if limits change; setting `GOMAXPROCS` explicitly disables both behaviours.
- **GC**: a concurrent mark-sweep collector paced by `GOGC` (default 100: the heap may grow by roughly 100% of live heap plus roots before the next cycle). Since Go 1.19 `GOMEMLIMIT` (or `debug.SetMemoryLimit`) adds a soft total memory limit; the GC works harder as it is approached, but GC CPU is capped at roughly 50% so it cannot always prevent exceeding it. The Green Tea collector is the default since Go 1.26.
- **Escape analysis**: the compiler places values on the stack unless they may outlive the frame (returned pointers, stored in heap objects, captured by escaping closures, many conversions to interfaces). `go build -gcflags=-m` prints decisions.
- **Interfaces**: satisfied implicitly. An interface value is a (type, value) pair and is nil only when both are nil; a nil `*T` stored in an `error` is a non-nil error.
- **Generics (since Go 1.18)**: type parameters with constraints (`any`, `comparable`, `cmp.Ordered`, union constraints). Go 1.27 adds methods with their own type parameters; interface methods still cannot declare type parameters.
- **Errors**: values returned last; `fmt.Errorf("...: %w", err)` wraps; `errors.Is` matches sentinels and `errors.As` extracts types through the chain; `errors.Join` and multiple `%w` verbs (since Go 1.20) build multi-errors. `panic` is for programmer errors; `recover` works only in a deferred function of the panicking goroutine, and an unrecovered panic in any goroutine terminates the process.
- **Context**: `context.Context` carries cancellation, deadlines and request-scoped values down the call tree; `WithCancelCause` (1.20) and `AfterFunc` (1.21) extend it.
- **Modules**: Minimal Version Selection picks, for each module, the highest of the minimum versions required anywhere in the graph; `go.sum` pins content hashes checked against the checksum database (`GOSUMDB`, default `sum.golang.org`) when fetched via `GOPROXY` (default `https://proxy.golang.org,direct`). `replace` and `exclude` apply only in the main module.
- **Compatibility and toolchains**: the Go 1 compatibility promise covers source compatibility of the language and standard library. Since Go 1.21 the `go` line is a hard minimum and, with `GOTOOLCHAIN=auto` (default), the `go` command runs or downloads the toolchain named by the `go`/`toolchain` lines when the bundled one is older. GODEBUG defaults follow the main module's `go` line.
- **Loop variables**: since Go 1.22 each iteration of a `for` loop creates fresh variables (for files compiled under a `go` line of 1.22 or later), removing the classic closure-capture bug; `for i := range n` over integers also arrived in 1.22.

## Implementation patterns

Nil interface pitfall and fix:
```go
type ValidationError struct{ Field string }

func (e *ValidationError) Error() string { return "invalid " + e.Field }

// Wrong: returns a non-nil error interface holding a nil *ValidationError.
func validateBad(ok bool) error {
	var ve *ValidationError
	if !ok {
		ve = &ValidationError{Field: "name"}
	}
	return ve // err != nil is always true for callers
}

// Right: return the untyped nil explicitly.
func validate(ok bool) error {
	if !ok {
		return &ValidationError{Field: "name"}
	}
	return nil
}
```

Bounded fan-out with cancellation and error propagation:
```go
import "golang.org/x/sync/errgroup"

func fetchAll(ctx context.Context, ids []string) ([]Item, error) {
	g, ctx := errgroup.WithContext(ctx)
	g.SetLimit(8)
	items := make([]Item, len(ids)) // each goroutine writes only its own index
	for i, id := range ids {        // Go 1.22+: i and id are per-iteration
		g.Go(func() error {
			it, err := fetch(ctx, id)
			if err != nil {
				return fmt.Errorf("fetch %s: %w", id, err)
			}
			items[i] = it
			return nil
		})
	}
	if err := g.Wait(); err != nil {
		return nil, err
	}
	return items, nil
}
```

HTTP client call with deadline and body handling:
```go
var client = &http.Client{Timeout: 10 * time.Second} // the zero-value client has no timeout

func getJSON(ctx context.Context, url string, v any) error {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
	if err != nil {
		return err
	}
	resp, err := client.Do(req)
	if err != nil {
		return fmt.Errorf("GET %s: %w", url, err)
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		_, _ = io.Copy(io.Discard, io.LimitReader(resp.Body, 64<<10)) // drain so the connection can be reused
		return fmt.Errorf("GET %s: status %d", url, resp.StatusCode)
	}
	return json.NewDecoder(io.LimitReader(resp.Body, 10<<20)).Decode(v)
}
```

HTTP client rules behind that pattern:
- Create an `http.Client` (and its `Transport`) once and share it; both are safe for concurrent use, and the transport caches connections. A client per request defeats keep-alive and leaks idle connections.
- When `err == nil` the response always has a non-nil `Body`; close it on every path, and read it to EOF (bounded) if you want the connection reused. A non-2xx status is not an error.
- A request body is a single-use stream. Retries and 307/308 redirects need `Request.GetBody`; `http.NewRequest` sets it for `*bytes.Buffer`, `*bytes.Reader` and `*strings.Reader`. For any other reader, set `GetBody` yourself or buffer the body before retrying, or the retry sends an empty body.
- When streaming a multipart body through `io.Pipe`, write the parts sequentially from one goroutine and close the writer (with `CloseWithError` on failure); concurrent writes to one `multipart.Writer` corrupt the body.

Creating or replacing files:
- All files in one directory form one package (apart from a `_test` external test package). Before writing a new file, read the `package` clause of a sibling file and reuse it; write exactly one package clause per file. Then run `go vet ./...` and `go test ./...` for the affected packages; `go build` alone does not check test files.

CI gate:
```text
test -z "$(gofmt -l .)"
go vet ./...
go mod tidy -diff                      # Go 1.23+; exits non-zero if go.mod/go.sum need changes
go mod verify
go test -race -count=1 ./...
go run golang.org/x/vuln/cmd/govulncheck@latest ./...
```

Release build:
```text
CGO_ENABLED=0 GOOS=linux GOARCH=amd64 go build -trimpath -ldflags="-s -w" -o bin/app ./cmd/app
go version -m bin/app                  # toolchain, module versions, VCS revision and build settings
```
Deeper procedures are in the reference files.

## Troubleshooting

- Hang or deadlock: send `SIGQUIT` (or fetch `/debug/pprof/goroutine?debug=2`) to dump all goroutine stacks; group them by blocking location (`chan receive`, `sync.Mutex.Lock`, `select`).
- Memory growth: diff two heap profiles with `go tool pprof -base` on `inuse_space`; read `runtime/metrics` (`/gc/heap/live:bytes`, `/memory/classes/total:bytes`) to separate live heap from stacks and runtime overhead.
- High GC CPU: `GODEBUG=gctrace=1` prints one line per cycle with heap sizes and goal; reduce allocation rate (inspect `-gcflags=-m` escapes) before raising `GOGC`.
- Latency spikes without CPU saturation: capture an execution trace (`runtime/trace`, or `trace.FlightRecorder` since Go 1.25) and look for scheduler latency, GC assists and blocking syscalls.
- Unexpected dependency version: `go mod why -m <module>` and `go mod graph` show who requires it; MVS chooses the highest minimum.
