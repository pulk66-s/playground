# Rust algorithm basics (2022)

Classic exercises re-implemented in **Rust** while learning ownership, `Vec` and `String`
handling. Each one is a standalone Cargo crate.

| Crate | What it does |
|---|---|
| [`sort/bubble_sort`](sort/bubble_sort/src/bubble.rs) | Bubble sort on a `Vec<i32>`, repeated passes until no swap occurs; split into a module (`bubble.rs`) and a `main.rs` driver |
| [`str_to_word_array`](str_to_word_array/src/main.rs) | Splits a string into words on any character of a separator set, dropping empty words (a port of the classic C `str_to_word_array` exercise) |

```bash
cd sort/bubble_sort && cargo run
cd str_to_word_array && cargo run   # ["Hello", "world!"]
```

Written between December 2022 and January 2023.
