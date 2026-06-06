![Banner](images/banner.png)

![Rust](https://img.shields.io/badge/language-Rust-orange)

# while-nos-rust
💻 Rust implementation of Natural Operational Semantics (NOS) for the WHILE programming language

## Table of Contents  

1. [About](#about)  
2. [Features](#features)  
3. [Requirements](#requirements)  
4. [Installation](#installation)  
5. [Usage](#usage)  

---

## About  

This project implements the **Natural Operational Semantics** of the **WHILE** language in Rust. Programs are represented as an abstract syntax tree and executed by applying formal inference rules (`[ass]`, `[skip]`, `[comp]`, `[if_tt]`, `[if_ff]`, `[while_tt]`, `[while_ff]`, and do-while).

---

## Features  

- **Abstract Syntax Tree** – Algebraic data types for arithmetic expressions (`AExp`), boolean expressions (`BExp`), and statements (`Stm`).
- **Semantic Evaluation** – `solve_a` and `solve_b` evaluate expressions against a program state.
- **Natural Operational Semantics** – The `nos` function executes statements according to formal semantic rules.
- **Control Flow** – Support for assignment, skip, composition, `if`, `while`, and `do-while` constructs.
- **Bitwise Operations** – Shift left (`Shl`), shift right (`Shr`), and bitwise AND (`Iand`).
- **Demo Programs** – Seven named examples covering skip, assignment, conditionals, loops, and bitwise operations.

---

## Requirements

- **Rust** (1.70 or higher recommended) – Install via [rustup](https://rustup.rs/).
- **Cargo** – Included with the Rust toolchain.
- **Git** – Required for cloning the repository.

---

## Installation

### 1. Clone the repository
```bash
git clone https://github.com/Amit-Bruhim/while-nos-rust.git
```

### 2. Navigate into the project folder
```bash
cd while-nos-rust
```

### 3. Build the project
```bash
cargo build
```

---

## Usage  

Run the built-in demo suite:

```bash
cargo run
```

This executes **seven named demo programs** in one run. Each demo prints its description, pseudocode, initial state, and final state.

| Demo | What it shows |
|------|----------------|
| Skip | State remains unchanged |
| Sequential Assignment | `x := 10; x := x + 5` |
| Conditional | `if x >= 10 then y := 1 else y := 0` |
| Factorial (While Loop) | Computes `5! = 120` |
| Bitwise Shifts | `3 << 2` and `20 >> 2` |
| Multiply via Shifts | Multiplication using shift operations |
| Do-While Countdown | Body runs at least once |

![Demo Output](images/demo_output.png)
