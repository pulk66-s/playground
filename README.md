# Playground — algorithms, simulations and quantum computing notes (2021 → 2024)

Hugo Marrassé's personal learning projects from 2021 to 2024, gathered in one repository.
It moves from small scripts and LeetCode-style exercises (Python, C++, Rust) through
numerical and geometric simulations to quantum computing: a year of study notes written
during an exchange at the University of Kent, then an MSc dissertation that ran Grover's
search on IBM quantum processors.

## Featured: quantum search on real IBM hardware

**[09 — Clustered Database Architecture with Quantum Superposition](09-quantum-memory-dissertation-2024/)**
(MSc Advanced Computer Science dissertation, University of Kent, September 2024)

- **Question:** can Grover's algorithm serve as the search engine of a hybrid
  quantum–classical database, and how far does it go on current hardware?
- **Design:** files are encoded as basis states, and each database node holds a
  superposition of its files. A multi-controlled X checks which node contains a file, and
  Grover's algorithm retrieves it (Qiskit prototype).
- **Experiments:** Grover circuits run on IBM **Brisbane, Kyoto, Osaka and Sherbrooke**
  (10 000 shots each). With 3 qubits the target state is measured with probability
  **0.46–0.62**, against 0.125 for a random guess. With 4 qubits, using both the textbook
  circuit and an improved published variant, the output cannot be told apart from noise.
- **Takeaway:** on 2024 hardware without error correction, a useful quantum database is
  still a long way off. The dissertation sets out what would have to change first.

## Projects

| # | Folder | Period | Language | What | Highlights |
|---|---|---|---|---|---|
| 09 | [quantum-memory-dissertation-2024](09-quantum-memory-dissertation-2024/) | Jun–Sep 2024 | Python, Qiskit | MSc dissertation: Grover-based quantum database | Runs on 4 IBM quantum processors; report, logbook, notebooks |
| 08 | [orbit-simulator-2024](08-orbit-simulator-2024/) | Feb 2024 | Python, pygame | Earth–Moon orbit simulation from Newton's law of gravitation | Physics derived step by step in the README, then integrated with a fixed 1-hour time step |
| 07 | [quantum-notes-2023](07-quantum-notes-2023/) | Oct 2023 – Apr 2024 | LaTeX, Markdown, Qiskit | Quantum computing study notes (University of Kent exchange year) | Proofs of HXH = Z, Deutsch–Jozsa, teleportation; Bell states; linear algebra |
| 06 | [bezier-curves-2023](06-bezier-curves-2023/) | Apr 2023 | Python, SciPy, matplotlib | Bézier curves of any degree from Bernstein polynomials | Write-up of the theory (in French) + plotter reading control points from files |
| 05 | [kitchen-management-2023](05-kitchen-management-2023/) | Jan 2023 | Rust, GTK 4 | Desktop app listing fridge contents from a Notion database | gtk4-rs UI, Notion REST API via reqwest; layered widgets / screens / API code |
| 04 | [rust-algo-2022](04-rust-algo-2022/) | Dec 2022 – Jan 2023 | Rust | Classic algorithms while learning Rust | Bubble sort, string splitting |
| 03 | [rust-euler-2022](03-rust-euler-2022/) | Dec 2022 – Jan 2023 | Rust | Project Euler problems 1–4 and 6 | One Cargo crate per problem |
| 02 | [algorithms-2022](02-algorithms-2022/) | Oct 2022 | Python, C++, Rust | LeetCode-style problems solved in several languages | Naive solution first, then an improved one, each explained |
| 01 | [csv-probability-tree-2021](01-csv-probability-tree-2021/) | Nov 2021 | Python, pandas | Nested conditional frequency tree over CSV columns | Recursive grouping into P(col_k given col_1..col_k-1) |

## Layout

```text
.
├── 01-csv-probability-tree-2021/
├── 02-algorithms-2022/
├── 03-rust-euler-2022/
├── 04-rust-algo-2022/
├── 05-kitchen-management-2023/
├── 06-bezier-curves-2023/
├── 07-quantum-notes-2023/
├── 08-orbit-simulator-2024/
└── 09-quantum-memory-dissertation-2024/
```

Each folder is self-contained and has its own README with build and run instructions.
The Rust projects build with `cargo run` and the Python projects run with a recent
Python 3. The Qiskit code targets the version named in each folder's README.

## History

Each folder started as its own repository and was imported here with its **full commit
history**, so `git log -- <folder>` shows the original commits and dates.

Credentials never belong in this repository. Code that talks to IBM Quantum or Notion
expects **your own** token from your local configuration (an environment variable or a
saved Qiskit account). An IBM Quantum token that appeared in an early commit has been
replaced throughout history by the placeholder `<IBM_QUANTUM_TOKEN>`.
