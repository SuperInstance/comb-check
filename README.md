# comb-check

[Source](https://github.com/SuperInstance/comb-check) · [API docs](https://docs.rs/comb-check) · [crates.io](https://crates.io/crates/comb-check)

`comb-check` reads a scalar netlist of ports, gates, and registers and refuses a combinational loop. On refusal it names one wire that closes the loop. It does not emit Verilog.

This is an independent crate. It does not compile Prolog, does not run a simulator, and does not change another compiler's scalar contract. A legal netlist is not a timing proof. A loop refusal is not a claim that Icarus would have rejected the loop.

## Install

```sh
cargo add comb-check
```

The library name is `comb_check`. The crate is independent.

```rust
use comb_check::{check_loops, Direction, Gate, Netlist, Port};

let design = Netlist {
    module: "half_adder".into(),
    ports: vec![
        Port { name: "a".into(), direction: Direction::Input, width: 1 },
        Port { name: "b".into(), direction: Direction::Input, width: 1 },
        Port { name: "sum".into(), direction: Direction::Output, width: 1 },
        Port { name: "carry".into(), direction: Direction::Output, width: 1 },
    ],
    gates: vec![
        Gate { op: "xor".into(), inputs: vec!["a".into(), "b".into()], output: "sum".into() },
        Gate { op: "and".into(), inputs: vec!["a".into(), "b".into()], output: "carry".into() },
    ],
    registers: vec![],
};
check_loops(&design).unwrap();
```

## Level 1 — check one netlist

`check_loops(&design)` returns `Ok(())` when the combinational graph has no cycle. It returns `Err` with `combinational loop closes on NAME` when a cycle exists.

A self-loop `not y -> y` fails and names `y`. A two-gate cycle fails and names a wire on that cycle.

## Level 2 — what counts as combinational

Each gate input combinationally drives that gate's output. A register output Q is a combinational source. D, clock, and reset do not combinationally drive Q.

A cycle that goes through a register therefore passes. That path is sequential feedback. It is not a combinational loop. A combinational cycle that sits beside a register still fails.

The operator string on a gate is recorded and is not interpreted. Every listed input is treated as a combinational predecessor of the output.

## Level 3 — fill the netlist from a compiler

`comb-check` owns a small `Netlist`. A caller that already has another compiler's design IR copies ports, gates, and registers into that struct. The checker does not take a dependency on that compiler, and it does not emit Verilog.

`prolog-hdl` still compiles combinational loops, because its scalar contract stops at names, drivers, widths, and missing nets. Icarus Verilog 12.0 on this Thor accepted `assign y = ~y` and `assign y = a & y`. Those compiles stay legal there. This crate is the separate refusal.

## Level 4 — what a pass does not prove

A pass shows that this netlist has no combinational cycle under the register rule above. It does not show setup or hold timing, that Icarus would have rejected a loop, that the Prolog rules were the intended circuit, or that a board was wired to those names.

Clock or reset declared as an output, a combinational internal clock, an unused wide input, and a module with only an input port are outside this crate.

## For agents

1. Fill `Netlist` with the ports, gates, and registers you actually have.
2. Call `check_loops`. On `Err`, keep the named wire. Do not emit Verilog from this crate.
3. Treat a register in the cycle as a break. Do not report that path as a combinational loop.
4. Do not treat a pass as a timing proof, and do not treat a refusal as an Icarus reject.
5. Read [docs/guide.md](docs/guide.md) for the walk and [docs/agents.md](docs/agents.md) for the call contract.

## Related crates

- [`guard-verilog`](https://crates.io/crates/guard-verilog): emits loop-free gates from a checked rule
- [`prolog-hdl`](https://crates.io/crates/prolog-hdl): compiles gates and registers, and does not refuse loops
- [`vcd-facts`](https://crates.io/crates/vcd-facts): reads what a simulator recorded

## License

MIT OR Apache-2.0.
