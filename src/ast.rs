pub type VarName = String;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum AExp {
    Num(i32),
    Var(VarName),
    Add(Box<AExp>, Box<AExp>),
    Mult(Box<AExp>, Box<AExp>),
    Sub(Box<AExp>, Box<AExp>),
    Iand(Box<AExp>, Box<AExp>),
    Shr(Box<AExp>, Box<AExp>),
    Shl(Box<AExp>, Box<AExp>),
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum BExp {
    True,
    False,
    Aeq(AExp, AExp),
    Beq(Box<BExp>, Box<BExp>),
    Gte(AExp, AExp),
    Neg(Box<BExp>),
    And(Box<BExp>, Box<BExp>),
}

#[derive(Debug, Clone)]
pub enum Stm {
    Ass(VarName, AExp),
    Skip,
    Comp(Box<Stm>, Box<Stm>),
    If(BExp, Box<Stm>, Box<Stm>),
    While(BExp, Box<Stm>),
    DoWhile(Box<Stm>, BExp),
}

// Convenience builders for constructing programs in a readable way.
pub fn num(n: i32) -> AExp {
    AExp::Num(n)
}

pub fn var(name: &str) -> AExp {
    AExp::Var(name.to_string())
}

pub fn add(left: AExp, right: AExp) -> AExp {
    AExp::Add(Box::new(left), Box::new(right))
}

pub fn sub(left: AExp, right: AExp) -> AExp {
    AExp::Sub(Box::new(left), Box::new(right))
}

pub fn mult(left: AExp, right: AExp) -> AExp {
    AExp::Mult(Box::new(left), Box::new(right))
}

pub fn shl(left: AExp, right: AExp) -> AExp {
    AExp::Shl(Box::new(left), Box::new(right))
}

pub fn shr(left: AExp, right: AExp) -> AExp {
    AExp::Shr(Box::new(left), Box::new(right))
}

pub fn aeq(left: AExp, right: AExp) -> BExp {
    BExp::Aeq(left, right)
}

pub fn gte(left: AExp, right: AExp) -> BExp {
    BExp::Gte(left, right)
}

pub fn neg(expr: BExp) -> BExp {
    BExp::Neg(Box::new(expr))
}

pub fn skip() -> Stm {
    Stm::Skip
}

pub fn ass(name: &str, expr: AExp) -> Stm {
    Stm::Ass(name.to_string(), expr)
}

pub fn seq(first: Stm, second: Stm) -> Stm {
    Stm::Comp(Box::new(first), Box::new(second))
}

pub fn iff(condition: BExp, then_branch: Stm, else_branch: Stm) -> Stm {
    Stm::If(condition, Box::new(then_branch), Box::new(else_branch))
}

pub fn whle(condition: BExp, body: Stm) -> Stm {
    Stm::While(condition, Box::new(body))
}

pub fn do_while(body: Stm, condition: BExp) -> Stm {
    Stm::DoWhile(Box::new(body), condition)
}
