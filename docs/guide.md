# comb-check guide

## Why the loop check is a separate crate

A scalar compiler can accept names, drivers, and widths and still emit a combinational loop. Icarus Verilog 12.0 on this Thor accepted `assign y = ~y` and `assign y = a & y`. Folding a loop refusal into that compiler would change its documented scalar contract. `comb-check` is the separate checker. It reads a netlist. It does not compile Prolog and it does not emit Verilog.

A legal netlist is not a timing proof. A loop refusal is not a claim that Icarus would have rejected the loop.

## The netlist

The caller fills `Netlist`:

- `ports` — name, direction, and declared width
- `gates` — operator, input wires, and one output wire
- `registers` — D, Q, clock, and an optional reset pin

The checker does not re-validate widths, drivers, or reserved names. Those jobs stay with the compiler that produced the netlist. This crate walks combinational dependence.

## Combinational edges

For each gate, every input wire has an edge to the output wire. The operator is ignored. A `mux` therefore has three combinational predecessors.

A register contributes nodes for D, Q, clock, and reset. It contributes no combinational edge into Q. Q is a source, like a primary input. D is a sink for the combinational walk.

That rule is the distinction the tests record:

| Netlist | Combinational graph | Result |
|---|---|---|
| Half adder: `xor` and `and` from `a` and `b` | acyclic | pass |
| `not y -> y` | self-loop on `y` | fail, names `y` |
| two gates, each driving the other's input | cycle | fail, names a wire on the cycle |
| `not q -> d` and a register from `d` to `q` | `q` drives `d`; the register does not drive `q` combinationally | pass |

The last row is a cycle in the sequential circuit. It is not a combinational loop, because the only path from `d` back to `q` waits for the clock.

## The walk

`check_loops` builds the graph, then depth-first searches wires in name order. A back edge to a wire still on the stack is a cycle. The error is `combinational loop closes on NAME`, where `NAME` is that wire.

On a self-loop the named wire is the looping net. On a longer cycle the named wire is one net on that cycle. The crate does not list every wire on the cycle.

## What a pass leaves unproved

Accepted netlists can still miss setup or hold, can still use a clock that Icarus will simulate as an ordinary wire, and can still be the wrong circuit. A refused loop can still compile in `prolog-hdl` and still be accepted by Icarus. Those measurements belong to the compiler sitting and the simulator sitting. This crate only reports the combinational cycle.
