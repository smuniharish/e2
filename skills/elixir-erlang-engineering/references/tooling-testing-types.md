# Elixir and Erlang tooling, testing and types

Use this reference for versions and compatibility, Mix, Hex and rebar3, lock files, formatting, Credo, Dialyzer, the Elixir type checker, ExUnit, StreamData, Common Test and upgrades. Versions were checked against hexdocs.pm/elixir (compatibility and deprecations page), the Elixir blog and erlang.org release notes; re-check before relying on them.

## Versions and compatibility (checked 2027-01)

| Item | Status |
|---|---|
| Elixir latest minor | v1.20 (released June 2026), gradually typed |
| Elixir support | bug fixes for the latest minor; security patches for the last five minors (1.16 to 1.20) |
| Elixir 1.20 on OTP | Erlang/OTP 27 to 29 |
| Elixir 1.19 on OTP | Erlang/OTP 26 to 28 |
| Erlang/OTP latest | OTP 29 (29.2.x) |

OTP 29 changes to be aware of: experimental native records (EEP 79), an `-unsafe` function attribute with `xref` able to report calls to unsafe or undocumented functions, the current directory moved to the end of the code path, the `ssh` daemon no longer enabling shell, exec or SFTP by default, new hardening guides for `ssl` and `inets`, old-style guard type tests scheduled for removal in OTP 30, and a changed `array` external representation that older releases cannot decode. Read the release notes in full before upgrading.

## Mix, Hex and rebar3

- `mix.lock` pins exact versions and checksums of every dependency; commit it for applications and libraries alike (Hex ignores a library's lock when it is a dependency).
- `mix deps.get` respects the lock; `mix deps.update name` changes it deliberately; `mix deps.unlock --unused` cleans up.
- `mix hex.outdated` lists available updates; `mix hex.audit` reports retired packages and security advisories and exits non-zero when it finds any (Hex 2.8+ includes advisories).
- `mix deps.audit` from `mix_audit` checks dependencies against the Elixir security advisories database; `--ignore-advisory-ids` documents accepted risks and `--format json` feeds CI tooling.
- Erlang projects use rebar3 with `rebar.lock`; `rebar3 deps`, `rebar3 upgrade name`, `rebar3 xref`, `rebar3 dialyzer`, `rebar3 ct`.
- Mix projects can depend on rebar3 packages and vice versa through Hex.
- Private organisations or self-hosted repositories need authentication keys; keep them in CI secrets, not in `mix.exs`.

## Formatting and Credo

- `mix format` with `.formatter.exs`; CI runs `mix format --check-formatted`. Import dependency formatter rules with `import_deps`.
- Credo (`mix credo --strict`) checks consistency, readability, refactoring opportunities and warnings; disable checks in `.credo.exs` with a reason rather than inline.
- Erlang: `erlfmt` is the common formatter; `elvis` provides style checks.

## The Elixir type checker

- Since v1.17 the compiler infers types of patterns and guards and reports type violations; v1.18 extended inference; v1.19 added type checking of protocols and anonymous functions; v1.20 type-checks all programs using inference with set-theoretic types.
- The checker uses a `dynamic()` type for values it cannot fully determine, narrowing with patterns and guards, and reports only violations it can prove (no false positives by design). It also reports dead code such as unreachable clauses.
- Findings appear as compiler warnings; `mix compile --warnings-as-errors` makes them fail CI.
- User-written type signatures in the new system are not shipped as of v1.20. `@spec` and `@type` remain documentation and Dialyzer inputs.
- v1.20 also added the `:module_definition` compiler option (for example `elixirc_options: [module_definition: :interpreted]`) to reduce compile cost for large module bodies; measure before adopting.

## Dialyzer

```elixir
# mix.exs
def project do
  [
    app: :inventory,
    dialyzer: [
      plt_add_apps: [:mix, :ex_unit],
      plt_core_path: "priv/plts",
      plt_file: {:no_warn, "priv/plts/dialyzer.plt"},
      flags: [:error_handling, :unmatched_returns, :extra_return, :missing_return]
    ]
  ]
end
```
- Dialyzer uses success typing: it reports code that will definitely fail, not code that might. It misses many bugs and its messages need interpretation.
- Build PLTs once and cache them in CI keyed on Elixir, OTP and lock file versions; PLT builds are slow.
- Ignore files (`.dialyzer_ignore.exs`) should list specific warnings with reasons; remove entries when the code changes.
- Dialyzer and the Elixir type checker complement each other; keep both while the type system matures.

## ExUnit

```elixir
defmodule Inventory.StockTest do
  use Inventory.DataCase, async: true      # SQL sandbox allows async DB tests

  describe "reserve/2" do
    test "fails when stock is insufficient" do
      item = insert!(:item, quantity: 1)
      assert {:error, :insufficient_stock} = Inventory.Stock.reserve(item.id, 2)
    end
  end
end
```
- `async: true` runs test modules concurrently; use it when tests do not share global state (named processes, application env, ETS without per-test names).
- Ecto SQL sandbox isolates database tests in transactions; processes spawned by the test need `Ecto.Adapters.SQL.Sandbox.allow/3` or shared mode.
- Use `start_supervised!/1` to start processes under the test supervisor so they stop between tests.
- Avoid `Process.sleep` for synchronisation; use `assert_receive` with a timeout, monitors, or synchronous calls.
- Record the seed (`mix test --seed N`) when reporting flaky failures; `mix test --repeat-until-failure N` (Elixir 1.17+) helps reproduce them.
- Mox defines mocks against behaviours; define behaviours at boundaries (HTTP clients, payment gateways) rather than mocking modules you own.

## StreamData property tests

```elixir
use ExUnitProperties

property "encode/decode round-trips" do
  check all order <- order_generator(), max_runs: 500 do
    assert {:ok, ^order} = Orders.Codec.decode(Orders.Codec.encode(order))
  end
end
```
Use properties for codecs, parsers and pure domain rules, following the property-test rule in [engineering rules](../../../principles/engineering-rules.json). Keep generators close to real data shapes and shrinkable.

## Common Test and EUnit (Erlang)

- EUnit for unit tests inside Erlang modules; Common Test for integration and system tests with suites, groups, configuration and multi-node setups.
- `ct_doctest` (OTP 29) runs documentation examples as tests.
- `rebar3 ct --cover` and `rebar3 eunit` in CI; PropEr provides property-based testing for Erlang.

## Upgrade procedure

1. Check the Elixir compatibility table for the target Elixir and OTP pair; upgrade OTP and Elixir in separate steps where possible.
2. Read the Elixir changelog and deprecations table and the OTP release notes (including "potential incompatibilities").
3. Update CI images and `.tool-versions` (asdf, mise) together.
4. Run `mix deps.clean --all` and recompile everything after an OTP change; compiled BEAM files and NIFs from older releases may not load.
5. Compile with warnings as errors; new type checker warnings usually reveal real bugs or dead code.
6. Run the full test suite, Dialyzer (rebuild PLTs), Credo and Sobelow.
7. Deploy to a canary and compare memory, scheduler utilisation and latency with the previous release.
