# RTL design, CDC and synthesis

Freshness: language facts checked against the IEEE 1800-2023 and IEEE 1076-2019 standard pages on 2027-01-02. Synthesis tool support for language features varies by vendor and version; confirm in each tool's user guide.

## 1. Synthesisable coding rules

### SystemVerilog
| Rule | Reason |
|---|---|
| Sequential logic in `always_ff @(posedge clk ...)` with only `<=` | Models flip-flops; tools check that the block infers registers |
| Combinational logic in `always_comb` with only `=` and a default for every output | Automatic sensitivity; tools warn if a latch is inferred |
| Intentional latches only in `always_latch` | Makes intent explicit and reviewable |
| One `always_ff` drives each register | Multiple drivers are illegal for variables under `always_ff` and unsynthesisable |
| Use `logic` and explicit widths; size literals (`8'd0`, `'0`) | Avoid silent truncation and extension |
| `unique case` / `priority case` only when the condition is a true design property | Synthesis may optimise on the assertion; simulators report violations |
| No `#` delays, `initial` (ASIC), `$display`, `fork`, classes, dynamic arrays in RTL | Simulation-only constructs |
| `typedef enum logic [N:0]` for states; `struct packed` for bus fields | Readable, typed, synthesisable |
| `genvar`/`generate` and parameters for structural replication | Elaborated at compile time |

Blocking vs non-blocking example:
```systemverilog
// WRONG: blocking in clocked block makes b see the new a in the same edge
always_ff @(posedge clk) begin a = in; b = a; end   // acts like one register
// RIGHT
always_ff @(posedge clk) begin a <= in; b <= a; end // two-stage shift
```

### VHDL
- Clocked process: `if rising_edge(clk) then ... end if;`, reset inside (synchronous) or before the clock check (asynchronous).
- Combinational process: `process(all)` (VHDL-2008 and later) or a complete sensitivity list; assign every output on every path.
- Use `ieee.numeric_std` (`unsigned`, `signed`) for arithmetic; avoid the non-standard `std_logic_arith`/`std_logic_unsigned`.
- Prefer `std_ulogic` where multiple drivers are not intended (resolution errors are then caught at analysis or elaboration).
- VHDL-2008 adds `process(all)`, reading `out` ports, conditional assignments in processes, fixed and floating-point packages and PSL; VHDL-2019 adds interfaces (mode views), conditional analysis, and more generic types. Tool support for 2019 is partial; GHDL added initial 2019 support in 6.0 (`--std=19`).

## 2. FSM encoding

```systemverilog
typedef enum logic [1:0] {IDLE, REQ, WAIT, DONE} state_t;
state_t state, next;

always_ff @(posedge clk or negedge rst_n)
  if (!rst_n) state <= IDLE; else state <= next;

always_comb begin
  next = state;                        // default: hold
  unique case (state)
    IDLE: if (start)   next = REQ;
    REQ:               next = WAIT;
    WAIT: if (ack)     next = DONE;
    DONE:              next = IDLE;
  endcase
end
```
| Encoding | Use |
|---|---|
| Binary | Area-sensitive, many states, ASIC |
| One-hot | FPGA (plentiful registers, fast decode); tools often re-encode automatically |
| Gray | State crosses a clock domain or low toggle power is needed |
| Explicit safe recovery | Radiation or high-reliability environments: illegal states go to a recovery state; disable tool re-encoding that drops unreachable states, per vendor attribute |

Keep outputs registered (Moore style) where timing or glitches matter. Assert that `state` is always a legal value.

## 3. Reset strategy

- Decide per register: control state and valid bits need reset; wide datapath registers often do not (saves routing and enables DSP/RAM inference).
- Asynchronous assert, synchronous de-assert:
```systemverilog
module rst_sync (input logic clk, arst_n, output logic rst_n);
  logic r1;
  always_ff @(posedge clk or negedge arst_n)
    if (!arst_n) {rst_n, r1} <= '0; else {rst_n, r1} <= {r1, 1'b1};
endmodule
```
- One reset synchroniser per clock domain; sequence resets between domains when protocols require it.
- Do not mix reset and non-reset registers in the same `always_ff` block: the non-reset registers acquire an unintended enable.
- FPGA: many vendors recommend synchronous, active-high resets and rely on configuration initial values; follow the vendor's coding guide.

## 4. Clock domain crossing

| Crossing | Technique |
|---|---|
| Single-bit level, slow changing | Two (or three for high frequency) flop synchroniser in destination domain, marked with the vendor attribute (`ASYNC_REG` on AMD/Xilinx) |
| Single-cycle pulse | Toggle synchroniser (toggle in source, synchronise, edge-detect in destination) or pulse handshake |
| Multi-bit control or data, low rate | Req/ack handshake: data held stable, only the qualifier is synchronised |
| Counter or pointer | Gray-code then synchronise (only one bit changes per increment) |
| Streaming data | Asynchronous FIFO with Gray-coded pointers (Cummings-style) or vendor FIFO IP |
| Reset | Reset synchroniser per domain |

Rules:
- Never synchronise each bit of a binary bus independently.
- No combinational logic between the source register and the first synchroniser flop (glitches can be captured).
- Constrain crossings: `set_max_delay -datapath_only` or `set_false_path` for synchroniser inputs per the tool's CDC guidance, and `set_clock_groups -asynchronous` for unrelated clocks. Over-broad false paths hide real bugs.
- Use a CDC tool (commercial structural CDC, vendor `report_cdc`) and review every reported crossing; simulation cannot show metastability.
- Record MTBF assumptions for high-frequency or safety-relevant synchronisers.

## 5. Synthesis basics

- Read the log, not just the summary: inferred latches, multi-driven nets, removed registers (often a sign of unconnected logic), black boxes, RAM/DSP inference results, width truncation warnings.
- Use vendor inference templates for block RAM, distributed RAM, shift registers and DSP multipliers; small style changes (asynchronous reset on RAM output, read-before-write semantics) decide whether a RAM infers.
- `keep`/`dont_touch` attributes only for debug or deliberate structures; they block optimisation.
- Parameters and generics are resolved at elaboration; check that the configuration synthesised is the one simulated.
- Yosys is the open-source synthesis framework (FPGA flows via nextpnr; ASIC flows via OpenROAD/OpenLane); it supports a Verilog-2005 subset plus some SystemVerilog, with broader SystemVerilog only through plugins or the commercial Verific front end. Front-ends such as sv2v or surelog/UHDM convert or parse SystemVerilog for open flows.

## 6. Timing basics

- Setup slack = required time - arrival time on the capturing edge; hold slack checks the same edge. Negative setup slack limits frequency; negative hold slack is a functional failure at any frequency.
- Constraints define everything: `create_clock`, `create_generated_clock` (or derived automatically from PLL/MMCM), `set_input_delay`/`set_output_delay`, `set_clock_groups`, `set_false_path`, `set_multicycle_path`.
- Check for unconstrained endpoints and clocks in the timing summary before trusting slack numbers.
- Fixes in order: correct constraints, restructure logic (pipeline, reduce logic levels and fan-out, register outputs), floorplanning or tool strategies.
- Multicycle paths must be guaranteed by the design (enable logic) and ideally asserted; they are a common source of silicon bugs.

## 7. Generator languages

- **Chisel** (Scala-embedded): parameterised generators elaborate to FIRRTL then SystemVerilog through CIRCT-based tooling. Verify the generated SystemVerilog with the same lint, simulation, formal and CDC flows; ChiselSim/ChiselTest support unit tests. Generated names and structure change between Chisel versions; pin the version.
- **Bluespec**: rule-based hardware description (BSV syntax or Bluespec Haskell syntax, compiled by the open-source `bsc`) with atomic rules and guarded interfaces; the compiler generates Verilog with scheduling that must be reviewed via compiler reports (rule conflicts, urgency warnings).
- Treat generated Verilog as a build artefact: regenerate in CI from the pinned generator and configuration; commit it only if downstream consumers need it, with a check that committed output matches regeneration.
- Other generator-style approaches (SpinalHDL, Amaranth, MyHDL, HLS) follow the same rule: verify what is synthesised.

## 8. Review checklist for RTL

- [ ] Every `always_comb`/combinational process assigns all outputs on all paths.
- [ ] Only `<=` in clocked blocks; only `=` in combinational blocks.
- [ ] Widths explicit; no unintended truncation warnings.
- [ ] Each crossing matches a pattern in section 4 and is constrained.
- [ ] Each register's reset decision is intentional.
- [ ] FSMs have defaults, legal-state assertions and defined recovery where needed.
- [ ] Synthesis log reviewed for latches, removed logic and inference results.
