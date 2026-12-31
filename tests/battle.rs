use comb_check::{check_loops, Direction, Gate, Netlist, Port, Register};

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

fn named_wire(err: &str) -> &str {
    err.strip_prefix("combinational loop closes on ")
        .unwrap_or("")
}

#[test]
fn half_adder_like_acyclic_netlist_passes() {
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
    let err = check_loops(&design).expect_err("not y -> y must fail");
    assert_eq!(named_wire(&err), "y");
}

#[test]
fn and_self_loop_fails_and_names_y() {
    let design = Netlist {
        module: "and_loop".into(),
        ports: vec![
            port("a", Direction::Input),
            port("y", Direction::Output),
        ],
        gates: vec![gate("and", &["a", "y"], "y")],
        registers: vec![],
    };
    let err = check_loops(&design).expect_err("and a, y -> y must fail");
    assert_eq!(named_wire(&err), "y");
}

#[test]
fn two_gate_cycle_fails_and_names_a_wire_on_the_cycle() {
    let design = Netlist {
        module: "two_gate_loop".into(),
        ports: vec![
            port("a", Direction::Input),
            port("y", Direction::Output),
        ],
        gates: vec![
            gate("xor", &["a", "y"], "n"),
            gate("not", &["n"], "y"),
        ],
        registers: vec![],
    };
    let err = check_loops(&design).expect_err("two-gate cycle must fail");
    let named = named_wire(&err);
    assert!(
        named == "n" || named == "y",
        "named wire {named:?} is not on the cycle; error was {err}"
    );
}

#[test]
fn register_break_in_a_cycle_passes() {
    // q combinationally drives d, and the register writes q from d.
    // The cycle goes through the register, so it is not a combinational loop.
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

#[test]
fn reset_register_break_in_a_cycle_passes() {
    let design = Netlist {
        module: "reg_rst_break".into(),
        ports: vec![
            port("clk", Direction::Input),
            port("rst", Direction::Input),
            port("q", Direction::Output),
        ],
        gates: vec![gate("not", &["q"], "d")],
        registers: vec![Register {
            d: "d".into(),
            q: "q".into(),
            clk: "clk".into(),
            reset: Some("rst".into()),
        }],
    };
    assert_eq!(check_loops(&design), Ok(()));
}

#[test]
fn combinational_cycle_beside_a_register_still_fails() {
    let design = Netlist {
        module: "mixed".into(),
        ports: vec![
            port("clk", Direction::Input),
            port("q", Direction::Output),
            port("y", Direction::Output),
        ],
        gates: vec![
            gate("not", &["y"], "y"),
            gate("not", &["q"], "d"),
        ],
        registers: vec![Register {
            d: "d".into(),
            q: "q".into(),
            clk: "clk".into(),
            reset: None,
        }],
    };
    let err = check_loops(&design).expect_err("the combinational self-loop must still fail");
    assert_eq!(named_wire(&err), "y");
}

#[test]
fn mux_acyclic_netlist_passes() {
    let design = Netlist {
        module: "mux".into(),
        ports: vec![
            port("sel", Direction::Input),
            port("low", Direction::Input),
            port("high", Direction::Input),
            port("y", Direction::Output),
        ],
        gates: vec![gate("mux", &["sel", "low", "high"], "y")],
        registers: vec![],
    };
    assert_eq!(check_loops(&design), Ok(()));
}
