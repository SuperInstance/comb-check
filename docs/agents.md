# comb-check agent contract

## Call

- `check_loops(design) -> Result<(), String>`
- `design` is a `Netlist` of `ports`, `gates`, and `registers`
- Fill `Netlist` from the caller's own IR, from lifted Verilog, or from Prolog source. Do not require this crate to depend on another compiler.

## Success

`Ok(())` means the combinational graph has no cycle. Gate inputs drive gate outputs. Register Q is a combinational source. A cycle that goes through a register is success.

## Failure

`Err` text is `combinational loop closes on NAME`. `NAME` is one wire on the cycle.

| Netlist | Result |
|---|---|
| half-adder-like acyclic gates | `Ok(())` |
| `not y -> y` | error naming `y` |
| two-gate cycle | error naming a wire on that cycle |
| cycle broken by a register | `Ok(())` |

On failure, emit no Verilog. This crate never emits Verilog.

## Invariants

- A combinational loop is refused. The named wire is on that loop.
- A register break is not reported as a combinational loop.
- A pass is not a timing proof.
- A refusal is not a claim that Icarus would have rejected the loop.
- The crate does not compile Prolog, does not run Icarus, and does not change `prolog-hdl`.
- Combinational loops stay legal in `prolog-hdl` because Icarus accepts them. This crate is the separate refusal.

## Does not prove

A pass does not prove setup or hold timing, that the netlist is the intended circuit, or that a board was wired to those names.

## Out of scope

Verilog emission, Prolog compile, proof replay, setup and hold timing, clock-as-output checks, combinational internal clocks, unused wide inputs, input-only modules, and any claim that a matching Icarus run is a board measurement.
