//! Refuse a combinational loop on a scalar netlist.
//!
//! The caller supplies ports, gates, and registers. `check_loops` walks
//! combinational edges only: each gate input drives that gate's output.
//! A register output is a combinational source. Data, clock, and reset
//! pins do not combinationally drive Q. A cycle that goes through a
//! register is therefore not a combinational loop.
//!
//! A pass is not a timing proof. A refusal is not a claim that a
//! simulator would have rejected the same Verilog. This crate does not
//! emit Verilog.
//!
//! ```
//! use comb_check::{check_loops, Direction, Gate, Netlist, Port};
//!
//! let half_adder = Netlist {
//!     module: "half_adder".into(),
//!     ports: vec![
//!         Port { name: "a".into(), direction: Direction::Input, width: 1 },
//!         Port { name: "b".into(), direction: Direction::Input, width: 1 },
//!         Port { name: "sum".into(), direction: Direction::Output, width: 1 },
//!         Port { name: "carry".into(), direction: Direction::Output, width: 1 },
//!     ],
//!     gates: vec![
//!         Gate { op: "xor".into(), inputs: vec!["a".into(), "b".into()], output: "sum".into() },
//!         Gate { op: "and".into(), inputs: vec!["a".into(), "b".into()], output: "carry".into() },
//!     ],
//!     registers: vec![],
//! };
//! assert!(check_loops(&half_adder).is_ok());
//! ```

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

/// Port direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Input port.
    Input,
    /// Output port.
    Output,
}

/// One scalar or declared port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    /// Port name.
    pub name: String,
    /// Direction.
    pub direction: Direction,
    /// Bit width as declared by the caller.
    pub width: u32,
}

/// One combinational gate.
///
/// Every name in `inputs` combinationally drives `output`. The operator
/// string is recorded and is not interpreted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {
    /// Operator name, such as `and`, `or`, `xor`, `not`, or `mux`.
    pub op: String,
    /// Input wires, in operand order.
    pub inputs: Vec<String>,
    /// Output wire.
    pub output: String,
}

/// One rising-edge register.
///
/// Q is a combinational source. D, clock, and reset do not
/// combinationally drive Q.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Register {
    /// Data input.
    pub d: String,
    /// Registered output.
    pub q: String,
    /// Clock.
    pub clk: String,
    /// Optional reset pin.
    pub reset: Option<String>,
}

/// A scalar netlist of ports, gates, and registers.
///
/// This is the checker's own type. It does not depend on another crate's
/// design IR.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Netlist {
    /// Module name, recorded and unused by the loop walk.
    pub module: String,
    /// Ports in caller order.
    pub ports: Vec<Port>,
    /// Combinational gates.
    pub gates: Vec<Gate>,
    /// Registers.
    pub registers: Vec<Register>,
}

/// Refuse a combinational loop.
///
/// On success the combinational graph has no cycle. On failure the error
/// names one wire on the cycle: `combinational loop closes on NAME`.
///
/// A cycle that includes a register is accepted, because the register
/// breaks the combinational path. That distinction is sequential
/// feedback, not a combinational loop.
pub fn check_loops(design: &Netlist) -> Result<(), String> {
    let graph = combinational_graph(design);
    let mut color: BTreeMap<&str, Color> = graph
        .keys()
        .map(|wire| (wire.as_str(), Color::White))
        .collect();

    for wire in graph.keys() {
        if color[wire.as_str()] == Color::White {
            if let Some(closed) = dfs(wire, &graph, &mut color) {
                return Err(format!("combinational loop closes on {closed}"));
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Color {
    White,
    Gray,
    Black,
}

fn combinational_graph(design: &Netlist) -> BTreeMap<String, BTreeSet<String>> {
    let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

    for port in &design.ports {
        graph.entry(port.name.clone()).or_default();
    }
    for gate in &design.gates {
        graph.entry(gate.output.clone()).or_default();
        for input in &gate.inputs {
            graph
                .entry(input.clone())
                .or_default()
                .insert(gate.output.clone());
            graph.entry(gate.output.clone()).or_default();
        }
    }
    for register in &design.registers {
        graph.entry(register.d.clone()).or_default();
        graph.entry(register.q.clone()).or_default();
        graph.entry(register.clk.clone()).or_default();
        if let Some(reset) = &register.reset {
            graph.entry(reset.clone()).or_default();
        }
    }
    graph
}

fn dfs<'a>(
    wire: &'a str,
    graph: &'a BTreeMap<String, BTreeSet<String>>,
    color: &mut BTreeMap<&'a str, Color>,
) -> Option<String> {
    color.insert(wire, Color::Gray);
    if let Some(next) = graph.get(wire) {
        for succ in next {
            match color.get(succ.as_str()).copied().unwrap_or(Color::White) {
                Color::White => {
                    if let Some(closed) = dfs(succ, graph, color) {
                        return Some(closed);
                    }
                }
                Color::Gray => return Some(succ.clone()),
                Color::Black => {}
            }
        }
    }
    color.insert(wire, Color::Black);
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port(name: &str, direction: Direction) -> Port {
        Port {
            name: name.into(),
            direction,
            width: 1,
        }
    }

    fn gate(op: &str, inputs: &[&str], output: &str) -> Gate {
        Gate {
            op: op.into(),
            inputs: inputs.iter().map(|name| (*name).to_string()).collect(),
            output: output.into(),
        }
    }

    #[test]
    fn half_adder_like_netlist_passes() {
        let design = Netlist {
            module: "half_adder".into(),
            ports: vec![
                port("a", Direction::Input),
                port("b", Direction::Input),
                port("sum", Direction::Output),
                port("carry", Direction::Output),
            ],
            gates: vec![
                gate("xor", &["a", "b"], "sum"),
                gate("and", &["a", "b"], "carry"),
            ],
            registers: vec![],
        };
        assert_eq!(check_loops(&design), Ok(()));
    }

    #[test]
    fn self_loop_not_y_to_y_fails_and_names_y() {
        let design = Netlist {
            module: "combo_loop".into(),
            ports: vec![port("y", Direction::Output)],
            gates: vec![gate("not", &["y"], "y")],
            registers: vec![],
        };
        let err = check_loops(&design).expect_err("self-loop must fail");
        assert!(
            err.contains('y') && err.contains("combinational loop closes on y"),
            "expected y in {err}"
        );
    }

    #[test]
    fn two_gate_cycle_fails_and_names_a_wire_on_the_cycle() {
        let design = Netlist {
            module: "two_gate_loop".into(),
            ports: vec![port("y", Direction::Output)],
            gates: vec![gate("not", &["y"], "n"), gate("not", &["n"], "y")],
            registers: vec![],
        };
        let err = check_loops(&design).expect_err("two-gate cycle must fail");
        let named = err
            .strip_prefix("combinational loop closes on ")
            .unwrap_or("");
        assert!(
            named == "n" || named == "y",
            "named wire {named:?} is not on the cycle n <-> y; error was {err}"
        );
    }

    #[test]
    fn register_break_in_a_cycle_passes() {
        let design = Netlist {
            module: "reg_break".into(),
            ports: vec![
                port("clk", Direction::Input),
                port("q", Direction::Output),
            ],
            gates: vec![gate("not", &["q"], "d")],
            registers: vec![Register {
                d: "d".into(),
                q: "q".into(),
                clk: "clk".into(),
                reset: None,
            }],
        };
        assert_eq!(check_loops(&design), Ok(()));
    }
}
