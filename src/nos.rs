use crate::ast::*;
use crate::semantics::*;

// The main Natural Operational Semantics function:
// nos: (Stm, State) -> State
pub fn nos(c: (Stm, State)) -> State {
    let (stm, state) = c;

    match stm {
        // Assignment: [ass]
        Stm::Ass(x, e) => update(&x, &e, &state),

        // Skip: [skip]
        Stm::Skip => state,

        // Composition: [comp]
        Stm::Comp(s1, s2) => {
            let state1 = nos((*s1, state));
            nos((*s2, state1))
        }

        // If: [if_tt] and [if_ff]
        Stm::If(b, s1, s2) => {
            if solve_b(&b, &state) == BVal::Tt{
                nos((*s1, state))
            } else {
                nos((*s2, state))
            }
        }

        // While: [while_tt] and [while_ff]
        Stm::While(b, s) => {
            if solve_b(&b, &state) == BVal::Tt{
                let next = Stm::Comp(s.clone(), Box::new(Stm::While(b, s)));
                nos((next, state))
            } else {
                state
            }
        }

        Stm::DoWhile(s, b) => {
            // First, execute the body once (do-part)
            let state1 = nos((*s.clone(), state));

            // After executing the body, check the condition
            if solve_b(&b, &state1) == BVal::Tt {
                // If the condition is true, repeat the do-while loop
                let next = Stm::DoWhile(s, b);
                nos((next, state1))
            } else {
                // If the condition is false, terminate and return the current state
                state1
            }
        }
    }
}