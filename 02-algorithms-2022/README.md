# Algorithm exercises (2022)

LeetCode-style problems, each solved in several languages so the same idea can be
compared across **Python**, **C++** and (for one problem) **Rust**. Every problem folder
has its own README with the statement and the reasoning.

| Problem | Languages | Idea |
|---|---|---|
| [Longest Consecutive Sequence](LongestConsecutiveSequence/) | Python, C++ | Deduplicate and sort, then scan for the longest run of consecutive values (the README discusses the O(n) requirement) |
| [Minimum Moves to Equal Array Elements](MinMoveToEqualArray/) | Python, C++ | Naive step-by-step simulation first, then a faster solution derived on paper from the gap between minimum and maximum (worked through in the README) |
| [Sort Integers by the Number of 1 Bits](SortIntegersbyTheNumberof1Bits/) | Python, C++, Rust | Bucket numbers by popcount, sort each bucket, concatenate |

## Running

```bash
python3 LongestConsecutiveSequence/python/main.py
g++ -std=c++17 -O2 LongestConsecutiveSequence/Cpp/main.cpp -o lcs && ./lcs
cargo run --manifest-path SortIntegersbyTheNumberof1Bits/Rust/main/Cargo.toml
```

Written in October 2022.
