# Verification: simulation, UVM, cocotb, assertions and formal

Freshness: Verilator, SymbiYosys and cocotb documentation checked on 2027-01-02 (Verilator guide "latest", SBY "latest", cocotb "stable"). Tool flags and APIs change between releases; confirm against the installed version.

## 1. Simulator selection

| Simulator | Languages | Notes |
|---|---|---|
| Verilator | SystemVerilog/Verilog (synthesisable subset plus growing testbench support) | Compiles to C++; very fast; 2-state; `--binary` builds a standalone executable; `--timing` enables delays and event controls; `--lint-only` for lint |
| Icarus Verilog | Verilog and a subset of SystemVerilog | Event-driven, 4-state; language generation via `-g2005`, `-g2012`, `-g2017`, `-g2023` style flags |
| GHDL | VHDL (87/93/2002/2008, initial 2019 support from 6.0) | `--std=08` or `--std=19`; LLVM, GCC or mcode backends |
| NVC | VHDL-2008 and later features | Open-source alternative to GHDL |
| Commercial (Questa, Xcelium, VCS, Riviera-PRO) | Full SystemVerilog, VHDL, mixed-language, UVM, coverage | Required for most UVM sign-off and mixed-language designs |

Record the language mode flag per simulator in the build scripts; differences between simulators often come from defaulting to different editions.

Verilator example:
```text
verilator --lint-only -Wall -Isrc src/top.sv
verilator --binary --timing --trace -Wall -Isrc tb/tb_top.sv src/top.sv --top-module tb_top
./obj_dir/Vtb_top
```
Use `--x-assign unique --x-initial unique` at build time and run with `+verilator+rand+reset+2 +verilator+seed+<n>` across several printed seeds to expose designs that depend on uninitialised values, since Verilator does not model X.

## 2. Testbench architecture

- Self-checking: stimulus generator -> driver -> DUT -> monitor -> scoreboard comparing against a reference model; pass/fail is automatic.
- Constrained-random stimulus with a seed printed on every run and reproducible by re-running with that seed.
- Functional coverage (covergroups, or cocotb-coverage/pyuvm equivalents) tied to the verification plan; code coverage (line, toggle, branch, FSM) as a completeness check, not a goal.
- Drive inputs away from the sampling edge (or through clocking blocks) to avoid testbench/DUT races.
- Keep testbench code out of RTL directories and out of synthesis file lists.

## 3. cocotb

cocotb writes testbenches in Python, driving an HDL simulator (Icarus, Verilator, GHDL, NVC and commercial simulators) through VPI/VHPI.

```python
import cocotb
from cocotb.clock import Clock
from cocotb.triggers import RisingEdge, ClockCycles

@cocotb.test()
async def counts_when_enabled(dut):
    cocotb.start_soon(Clock(dut.clk, 10, unit="ns").start())
    dut.rst_n.value = 0
    dut.en.value = 0
    await ClockCycles(dut.clk, 2)
    dut.rst_n.value = 1
    dut.en.value = 1
    await ClockCycles(dut.clk, 5)
    await RisingEdge(dut.clk)
    assert int(dut.q.value) in range(5, 8), f"q={dut.q.value}"
```
- Assign with `dut.signal.value = ...`; assigning an out-of-range integer raises `ValueError` (cocotb 2.x). Values read back as `LogicArray`; convert explicitly and handle X/Z values before converting to `int`.
- Clock keyword arguments and some APIs changed between cocotb 1.x and 2.x (for example the `units` argument was renamed `unit` in 2.0); pin the cocotb version and follow the migration guide when upgrading.
- Run with the cocotb Makefiles or the Python runner API, under pytest in CI; collect JUnit XML results.
- Use a golden model in Python (NumPy, a reference implementation) for the scoreboard; keep checks in coroutines that monitor outputs every cycle.
- pyuvm provides UVM-style structure in Python; cocotb-bus and cocotbext packages provide bus drivers (AXI, Ethernet, PCIe models).

## 4. UVM

- UVM (Accellera, standardised as IEEE 1800.2) is a SystemVerilog class library for reusable verification: components (agent with sequencer, driver, monitor; scoreboard; environment; test), sequences, the factory and `uvm_config_db`, TLM ports and phasing.
- Use when verification IP will be reused across projects or teams, when commercial VIP is UVM-based, or when the organisation's flow requires it. Its cost is boilerplate and commercial simulator dependence (open-source simulator UVM support is incomplete).
- Keep sequences randomised with constraints; report coverage per agent; make scoreboards independent of driver timing.
- Register models (`uvm_reg`) generated from the same register description as RTL and software headers (for example SystemRDL or IP-XACT) keep all three consistent.

## 5. SystemVerilog assertions

```systemverilog
// request must be acknowledged within 1 to 4 cycles
a_req_ack: assert property (@(posedge clk) disable iff (!rst_n)
                            req |-> ##[1:4] ack);
// FIFO never written when full
a_no_overflow: assert property (@(posedge clk) disable iff (!rst_n)
                                !(wr_en && full));
// state is one of the legal encodings
a_legal_state: assert property (@(posedge clk) state inside {IDLE, REQ, WAIT, DONE});
// reachability check for formal and coverage
c_back_to_back: cover property (@(posedge clk) ack ##1 req);
```
- `|->` overlapping, `|=>` next-cycle implication; `$rose`, `$fell`, `$stable`, `$past` for history.
- Attach protocol assertions to interfaces or use `bind` so RTL files stay clean.
- In formal, use `assume property` for input constraints; every assumption narrows what is proved, so review assumptions as carefully as RTL and add covers to detect over-constraint (vacuity).
- Immediate assertions (`assert (cond)`) inside procedural code are useful for simulation checks; concurrent assertions are preferred for temporal properties.

## 6. Formal with SymbiYosys

```text
# counter.sby
[tasks]
prove
cover

[options]
prove: mode prove
prove: depth 20
cover: mode cover
cover: depth 30

[engines]
smtbmc

[script]
read -formal counter.sv
prep -top counter

[files]
counter.sv
```
- `sby -f counter.sby` runs all tasks; `bmc` checks assertions up to `depth` cycles (bounded), `prove` uses k-induction for unbounded proof (with `abc pdr` as an alternative engine), `cover` finds traces reaching each cover property, `live` checks liveness.
- Counterexample traces (VCD) appear in the task directory; replay them in a simulator if needed.
- Open-source Yosys reads Verilog plus a subset of SystemVerilog and immediate-style assertions; full SVA, broader SystemVerilog and VHDL through the `verific` front end require the commercial Tabby CAD Suite. Check that each property was parsed and counted before claiming results.
- Report: mode, depth, engine, assumption list, and whether each property is proved, passed BMC to depth N, or has a counterexample. "BMC passed to depth 20" is not a proof.
- Induction failures without a BMC counterexample usually mean the design can start in an unreachable state; strengthen with invariants (additional assertions) rather than assumptions.

## 7. Lint

- Verilator: `--lint-only -Wall`; waive individual warnings with `/* verilator lint_off WIDTH */` scoped tightly, or a configuration file with comments.
- Verible: `verible-verilog-lint` for style rules and `verible-verilog-format` for formatting SystemVerilog.
- VHDL: GHDL analysis with `--std=08` (or `--std=19`) and without `-frelaxed` so analysis stays strict; VSG (VHDL Style Guide) for style.
- Commercial lint and CDC tools (SpyGlass-class, Questa Lint/CDC, Ascent) for sign-off rule sets.
- Treat lint as a CI gate: new warnings fail; existing warnings tracked and reduced.

## 8. CI layout

```text
ci:
  lint:     verilator --lint-only -Wall; verible-verilog-lint; ghdl -a --std=08
  unit:     pytest tb/cocotb   (Verilator, Icarus, GHDL)
  formal:   sby -f formal/*.sby
  synth:    yosys or vendor batch synthesis; fail on latches and timing violations
  report:   upload coverage, formal status, synthesis utilisation and timing summary
```
Pin simulator and tool versions (containers such as OSS CAD Suite builds, or vendor tool versions in the runner image) so results are reproducible; record seeds for random tests.
