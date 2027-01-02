# BEAM and OTP runtime

Use this reference for process design, scheduling, mailboxes, memory and binaries, supervision trees, GenServer patterns and runtime introspection on the BEAM. Limits and defaults were checked against the Erlang/OTP documentation (efficiency guide, system limits, `erl` flags); confirm them for the OTP release in use.

## Processes and limits

| Resource | Default or behaviour | Control |
|---|---|---|
| Process count | 1,048,576 maximum by default | `+P` (range 1024 to 134,217,727) |
| Atom table | 1,048,576 entries; atoms never garbage collected | `+t`; monitor `:erlang.system_info(:atom_count)` |
| Ports and sockets | 65,536 by default, also bounded by OS file descriptors | `+Q`, `ulimit -n` |
| ETS tables | no small fixed limit in recent OTP; each table costs memory | name and own tables deliberately |
| Message queue | unbounded | design back-pressure; `:message_queue_data` option |

A process is cheap (a few hundred words initially) but not free. Create processes for concurrency, isolation of failure or ownership of state, not to model every noun.

## Schedulers and preemption

- The VM runs one normal scheduler thread per logical core by default (`+S`), plus dirty CPU and dirty I/O schedulers.
- Processes are preempted after a reduction budget, giving soft real-time fairness. BIFs yield where implemented.
- NIFs run on the calling scheduler. A NIF that runs longer than about a millisecond without yielding degrades scheduling for everyone; mark long NIFs dirty (`ERL_NIF_DIRTY_JOB_CPU_BOUND` or IO-bound), chunk the work, or use a port.
- Scheduler utilisation: `:scheduler.utilization(1)` (OTP 21+) or `:recon.scheduler_usage(1000)`. High utilisation with low throughput often means lock contention on a single process or ETS table.
- Run queue length (`:erlang.statistics(:total_run_queue_lengths)`) that stays high means CPU saturation.

## Mailboxes and back-pressure

- `send` and `GenServer.cast` never block; an overloaded receiver accumulates messages until memory runs out.
- `GenServer.call` blocks the caller until reply or timeout (default 5,000 ms). After a timeout the reply may still arrive later; modern OTP uses aliases so late replies are dropped, but the callee still did the work.
- Selective receive scans the whole queue for a match; with a long queue every receive becomes slow. OTP optimises the common `make_ref`/receive pattern; avoid other patterns that match only recent messages in busy processes.
- Back-pressure options, from simplest: synchronous `call`; bounded `Task.async_stream` with `max_concurrency`; demand-driven pipelines (GenStage, Broadway); explicit load shedding by checking `Process.info(self(), :message_queue_len)`.

## Memory and binaries

- Each process has a private heap collected by a generational copying collector; collection is per process and short, but a process holding a large heap copies it on each major collection.
- Binaries up to 64 bytes are heap binaries (copied in messages). Larger binaries are reference-counted and stored off-heap; messages pass references.
- A process that handles large binaries briefly but allocates little else may not run GC soon, keeping the binaries alive. Symptoms: high `:erlang.memory(:binary)` with few processes.
- Matching a small slice of a large binary creates a sub-binary that keeps the whole parent alive; call `:binary.copy/1` before storing slices long term.
- Remedies: `:recon.bin_leak(10)` to find holders; `:erlang.garbage_collect(pid)` for diagnosis only; `hibernate` for mostly idle processes; do binary-heavy work in short-lived processes.
- Message passing copies terms (except large binaries and literals); sending a big map to many processes multiplies memory. Send keys and let receivers read ETS or `:persistent_term`.

## ETS and persistent_term

- ETS tables are owned by a process and deleted when it dies; own them from a supervised, long-lived process, or use an heir.
- Access modes: `:protected` (owner writes, all read) is a good default; `:public` allows any process to write and needs care about races between read and write.
- `read_concurrency: true` for read-heavy tables, `write_concurrency: true` (or `:auto`) for concurrent writers; measure, because both change memory layout.
- `:ets.update_counter/4` and `:ets.insert_new/2` are atomic; read-modify-write with separate lookup and insert is not.
- `:persistent_term` has free reads but updating or deleting a key triggers a global scan of all processes; use it for configuration that changes rarely.

## Supervision design

```elixir
defmodule Payments.Supervisor do
  use Supervisor

  def start_link(arg), do: Supervisor.start_link(__MODULE__, arg, name: __MODULE__)

  @impl true
  def init(_arg) do
    children = [
      {Payments.GatewayClient, []},            # others depend on it
      {Payments.Ledger, []},
      {Task.Supervisor, name: Payments.Tasks}
    ]

    Supervisor.init(children, strategy: :rest_for_one, max_restarts: 3, max_seconds: 5)
  end
end
```
Guidelines:
- Children start in order and stop in reverse order; put dependencies first.
- Restart intensity defaults to 3 restarts in 5 seconds. A child crash-looping faster escalates to the parent supervisor and eventually stops the application; this is deliberate, so size intensity to the failure you can tolerate rather than raising it to hide loops.
- `init/1` of every process blocks the supervisor; keep it fast and move I/O to `handle_continue/2`, so a slow dependency does not stall startup.
- External dependencies that may be down at boot (databases, APIs) should not crash their clients repeatedly; use backoff and report unavailability.
- Shutdown: children get `shutdown: 5000` ms by default (`:infinity` for supervisors). Processes that must drain work should trap exits and finish within the shutdown budget.
- Use `DynamicSupervisor` for children created at runtime and `PartitionSupervisor` to spread load over several supervisors or processes by key.

## Let it crash, precisely

| Situation | Handle how |
|---|---|
| Invalid user input, not-found record, remote 4xx | Return `{:error, reason}`; do not crash |
| Transient remote failure | Retry with backoff in the caller or a supervised task; bound attempts |
| Impossible state (invariant violated), corrupted process state | Crash; the supervisor restarts from known-good state |
| Bug in one request handler | Crash that request's process only (Phoenix and Cowboy isolate requests) |
Crashing is cheap only when state can be rebuilt. If a process holds state that cannot be recreated, persist it or move it elsewhere before relying on restarts.

## GenServer patterns and pitfalls

- Keep the GenServer module's public API as functions that wrap `call` and `cast`; callers never send raw messages.
- Do not perform slow I/O inside `handle_call` for many callers; either reply later with `GenServer.reply/2` from a task, or let callers do the work and use the server only for coordination.
- Handle unexpected messages in `handle_info/2` with a catch-all that logs at debug level; unmatched messages otherwise accumulate (OTP logs them by default for GenServer).
- Use `Process.monitor/1` to observe clients or resources and clean up on `:DOWN`.
- `:sys.get_state/1` and `:sys.trace/2` are for debugging; they block behind the mailbox and should not be used in production code paths.
- A named singleton is a serialisation point for the whole node (or cluster with `:global`); check whether that is intended.

## Introspection toolkit

| Tool | Use |
|---|---|
| `:observer.start()` | GUI: process list by memory and reductions, application trees, ETS, load charts |
| `observer_cli` (Hex) | terminal version for servers without a GUI |
| `:recon` | production-safe inspection: `proc_count/2`, `proc_window/3`, `bin_leak/1`, `info/1`, `node_stats_print/2` |
| `:recon_trace` | rate-limited function call tracing |
| `Process.info/2` | message queue length, memory, current stack trace of one process |
| `:erlang.memory/0` | totals by category (processes, binary, ets, atom, code) |
| `:instrument` and `:erts_alloc` flags | allocator-level memory analysis (advanced) |
| LiveDashboard (Phoenix) | web view of metrics, processes, ETS and OS data |
Always limit output and tracing scope on production nodes; unbounded tracing or listing every process on a node with millions of processes can itself cause an outage.
