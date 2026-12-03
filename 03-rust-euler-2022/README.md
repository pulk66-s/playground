# Project Euler in Rust (2022)

First steps in **Rust**, working through the opening [Project Euler](https://projecteuler.net/)
problems. Each exercise is a standalone Cargo crate.

| Crate | Problem | Approach |
|---|---|---|
| [`ex1`](ex1/src/main.rs) | #1 Multiples of 3 or 5 | Loop below 1000, sum multiples |
| [`ex2`](ex2/src/main.rs) | #2 Even Fibonacci numbers | Generate the sequence up to 4 000 000, sum even terms |
| [`ex3`](ex3/src/main.rs) | #3 Largest prime factor | Trial division up to √n, dividing n down as factors are found (u64) |
| [`ex4`](ex4/src/main.rs) | #4 Largest palindrome product | Search products of two 3-digit numbers, palindrome check by string reversal |
| [`ex6`](ex6/src/main.rs) | #6 Sum square difference | (Σi)² − Σi² for i = 1..100 |

Answers are not written here, in keeping with Project Euler's request; run a crate to
print its result:

```bash
cd ex3 && cargo run --release
```

Written between December 2022 and January 2023.
