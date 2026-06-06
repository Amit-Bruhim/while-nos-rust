use crate::ast::*;
use crate::nos::nos;
use crate::semantics::State;

pub struct Demo {
    pub name: &'static str,
    pub description: &'static str,
    pub pseudocode: &'static str,
    pub program: Stm,
    pub initial_state: State,
}

fn state(vars: &[(&str, i32)]) -> State {
    vars.iter()
        .map(|(name, value)| (name.to_string(), *value))
        .collect()
}

pub fn all_demos() -> Vec<Demo> {
    vec![
        Demo {
            name: "Skip",
            description: "The skip statement leaves the program state unchanged.",
            pseudocode: "skip",
            program: skip(),
            initial_state: state(&[("x", 42)]),
        },
        Demo {
            name: "Sequential Assignment",
            description: "Two assignments run in order, updating x twice.",
            pseudocode: "x := 10; x := x + 5",
            program: seq(ass("x", num(10)), ass("x", add(var("x"), num(5)))),
            initial_state: state(&[]),
        },
        Demo {
            name: "Conditional",
            description: "An if-statement chooses a branch based on a boolean guard.",
            pseudocode: "if x >= 10 then y := 1 else y := 0",
            program: iff(
                gte(var("x"), num(10)),
                ass("y", num(1)),
                ass("y", num(0)),
            ),
            initial_state: state(&[("x", 15)]),
        },
        Demo {
            name: "Factorial (While Loop)",
            description: "A while-loop computes factorial(5) by repeated multiplication.",
            pseudocode: "y := 1; while x != 0 do { y := y * x; x := x - 1 }",
            program: seq(
                ass("y", num(1)),
                whle(
                    neg(aeq(var("x"), num(0))),
                    seq(
                        ass("y", mult(var("y"), var("x"))),
                        ass("x", sub(var("x"), num(1))),
                    ),
                ),
            ),
            initial_state: state(&[("x", 5)]),
        },
        Demo {
            name: "Bitwise Shifts",
            description: "Shift-left and shift-right update x and y using bitwise operations.",
            pseudocode: "x := 3 << 2; y := 20 >> 2",
            program: seq(
                ass("x", shl(num(3), num(2))),
                ass("y", shr(num(20), num(2))),
            ),
            initial_state: state(&[]),
        },
        Demo {
            name: "Multiply via Shifts",
            description: "A while-loop multiplies using repeated shift-left and shift-right.",
            pseudocode: "a := 84; b := 32; while b != 0 do { a := a << 1; b := b >> 1 }",
            program: seq(
                ass("a", num(84)),
                seq(
                    ass("b", num(32)),
                    whle(
                        neg(aeq(var("b"), num(0))),
                        seq(
                            ass("a", shl(var("a"), num(1))),
                            ass("b", shr(var("b"), num(1))),
                        ),
                    ),
                ),
            ),
            initial_state: state(&[]),
        },
        Demo {
            name: "Do-While Countdown",
            description: "A do-while loop always runs its body at least once.",
            pseudocode: "x := 5; do { x := x - 1 } while x >= 3",
            program: seq(
                ass("x", num(5)),
                do_while(ass("x", sub(var("x"), num(1))), gte(var("x"), num(3))),
            ),
            initial_state: state(&[]),
        },
    ]
}

fn format_state(state: &State) -> String {
    if state.is_empty() {
        return "{}".to_string();
    }

    let mut pairs: Vec<_> = state.iter().collect();
    pairs.sort_by(|a, b| a.0.cmp(b.0));

    let body = pairs
        .into_iter()
        .map(|(name, value)| format!("{name} = {value}"))
        .collect::<Vec<_>>()
        .join(", ");

    format!("{{ {body} }}")
}

pub fn run_demo(demo: &Demo) {
    println!("=== {} ===", demo.name);
    println!("Description : {}", demo.description);
    println!("Program     : {}", demo.pseudocode);
    println!("Initial     : {}", format_state(&demo.initial_state));

    let final_state = nos((demo.program.clone(), demo.initial_state.clone()));
    println!("Final       : {}", format_state(&final_state));
    println!();
}

pub fn run_all_demos() {
    println!("WHILE Natural Operational Semantics — Demo Programs\n");

    for demo in all_demos() {
        run_demo(&demo);
    }
}
