use std::collections::HashMap;
use crate::ast::*;

// The 'state' is a map from variable name (String) to value (i32).
pub type State = HashMap<VarName, i32>;

// solve_a: AExp -> State -> i32
pub fn solve_a(e: &AExp, s: &State) -> i32 {
    match e {
        AExp::Num(m) => *m,
        // Default to 0 if the variable is not found
        AExp::Var(x) => *s.get(x).unwrap_or(&0), 
        AExp::Add(e1, e2) => solve_a(e1, s) + solve_a(e2, s), 
        AExp::Mult(e1, e2) => solve_a(e1, s) * solve_a(e2, s),
        AExp::Sub(e1, e2) => solve_a(e1, s) - solve_a(e2, s),
        AExp::Iand(e1, e2) => solve_a(e1, s) & solve_a(e2, s),
        AExp::Shr(e1, e2) => {
            let x = solve_a(e1, s);
            let y = solve_a(e2, s);
            let z = 1 << y;
            x/z
        }
        AExp::Shl(e1, e2) => {
            let x = solve_a(e1, s);
            let y = solve_a(e2, s);
            let z = 1 << y;
            x*z
        }
    }
}

// Boolean values used by the semantics (named after the formal "tt" / "ff" notation).
#[derive(PartialEq, Debug, Clone)]
pub enum BVal {
    Tt,
    Ff,
}

// solve_b: BExp -> State -> BVal (bool)
pub fn solve_b(e: &BExp, s: &State) -> BVal {
    match e {
        BExp::True => BVal::Tt, 
        BExp::False => BVal::Ff, 
        BExp::Neg(e1) => match solve_b(e1, s) {
            BVal::Tt => BVal::Ff,
            BVal::Ff => BVal::Tt,
        },
        BExp::Beq(e1, e2) =>
            if solve_b(e1, s) == solve_b(e2, s) {
                BVal::Tt
            } else {
                BVal::Ff
            },

        BExp::Aeq(e1, e2) =>
            if solve_a(e1, s) == solve_a(e2, s) {
                BVal::Tt
            } else {
                BVal::Ff
            },

        BExp::Gte(e1, e2) =>
            if solve_a(e1, s) >= solve_a(e2, s) {
                BVal::Tt
            } else {
                BVal::Ff
            },

        BExp::And(e1, e2) =>
            if solve_b(e1, s) == BVal::Tt && solve_b(e2, s) == BVal::Tt {
                BVal::Tt
            } else {
                BVal::Ff
            },
    }
}


// state update: to get a new state
pub fn update(x: &VarName, e: &AExp, s: &State) -> State {
    let mut new_state = s.clone();
    let value = solve_a(e, s);
    new_state.insert(x.clone(), value);
    new_state
}