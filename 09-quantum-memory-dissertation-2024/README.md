# Clustered Database Architecture with Quantum Superposition (MSc dissertation, 2024)

MSc Advanced Computer Science dissertation (module CO880 *Project and Dissertation*),
**University of Kent**, supervised by Prof. Frank Zhigang Wang, submitted September 2024.
Research logbook: June → August 2024.

## Research question

Can **Grover's search algorithm** be the search engine of a **hybrid quantum–classical
database**, and how far can such a design run on **today's quantum hardware**?

Classical search over an unsorted collection is O(N); Grover's algorithm finds a marked
item in O(√N) oracle calls. The dissertation reviews the quantum-computing background
(qubits, gates, circuits, the main algorithms, current applications and limits) and then
proposes a database architecture built around that speed-up.

## Proposed architecture

Described in the report (§3) and prototyped in [`code/qdb.ipynb`](code/qdb.ipynb):

- The database is split into **nodes** (clusters). Each file is encoded as a basis state,
  and each node holds the **equal superposition** of the states of the files it stores.
- **Membership check — "is this file in this node?"**: a multi-controlled X (Toffoli
  generalisation) flips an ancilla qubit when the node's register matches the requested
  state; measuring the ancilla tells which node holds the file.
- **Retrieval**: a Grover operator with an oracle marking the requested state is applied
  the optimal number of times, then the register is measured.
- Classical components keep storage, indexing and pre/post-processing; the quantum part
  only does the search (hybrid model).

The prototype uses 3-bit identifiers split over three nodes and runs on Qiskit's
statevector simulator. Limits stated in the code README: measuring collapses the node
state, so it has to be re-prepared after every query; and Grover gives a quadratic, not
exponential, speed-up.

## Experiments on IBM Quantum hardware

Notebooks in [`code/ibm_benchmark/`](code/ibm_benchmark/) (Qiskit 1.1, qiskit-ibm-runtime
0.27). Each builds a Grover circuit, transpiles it for the target backend with
`optimization_level=3`, and runs it with `SamplerV2` for **10 000 shots**. Results below
are read from the saved plots in the notebooks (`report/image*.png` are the same figures).

| Notebook | Backend | Circuit | Probability of the marked state | Uniform baseline |
|---|---|---|---|---|
| `results_kyoto.ipynb` | ibm_kyoto | 3-qubit Grover, target `011` | **0.619** | 0.125 |
| `results_osaka.ipynb` | ibm_osaka | 3-qubit Grover, target `011` | **0.556** | 0.125 |
| `results_brisbane.ipynb` | ibm_brisbane | 3-qubit Grover, target `011` | **0.459** | 0.125 |
| `results_sherbrooke.ipynb` | ibm_sherbrooke | 3-qubit Grover, target `011` | see note | 0.125 |
| `results_osaka_4qubits.ipynb` | ibm_kyoto (per the code) | 4-qubit Grover, target `0000` | 0.061 — all 16 outcomes between 0.056 and 0.071 | 0.0625 |
| `results_better_than_classical_grover_4qubit.ipynb` | least-busy backend | 4-qubit variant from a paper in [*npj Quantum Information* (2023)](https://www.nature.com/articles/s41534-023-00794-6) (5 qubits with ancilla), target `0000` | no clear peak — highest outcome 0.067 | ≈ 0.031 (1/32) |

**Finding.** With 3 qubits the marked state clearly dominates on every backend measured
(3.7× to 5× the uniform baseline). With 4 qubits the transpiled circuit is much deeper and
the output distribution is indistinguishable from uniform noise, for both the textbook
Grover circuit and the improved variant. On this 2024 hardware, without error
correction, the practical limit for this search was therefore **3 qubits**, i.e. 8
entries — far from database scale. The report concludes that a quantum database is a
long-term prospect that depends on error correction, higher gate fidelity and a hybrid
classical/quantum design.

Note: the saved output plot of the Sherbrooke notebook is byte-for-byte identical to the
Brisbane one, so no separate Sherbrooke figure is reported here.

## Repository layout

```text
code/
├── README.md                       # design notes, limitations, possible improvements
├── qdb.ipynb / qdb.py              # theoretical quantum database: membership check + Grover retrieval
├── index.html                      # index page of the benchmark notebooks
└── ibm_benchmark/
    ├── results_*.ipynb             # runs on IBM Brisbane, Kyoto, Osaka, Sherbrooke
    └── better_than_classical_grover/grover_circuit_generator_4q.py
report/
├── report.pdf                      # final dissertation (36 pages)
├── report.md                       # Markdown source of the report
├── abstract.md / abstract.pdf
├── logbook.md                      # research logbook, June–August 2024
├── dissertation.odt                # front matter: title page and access declaration
├── image*.png                      # result figures (Appendix C)
└── main.py                         # word-count helper
```

## Reproducing

```bash
python -m venv .venv && . .venv/bin/activate
pip install qiskit==1.1.2 qiskit-ibm-runtime==0.27.1 matplotlib==3.9.2 pylatexenc==2.10 jupyter
jupyter notebook code/qdb.ipynb          # simulator only, no account needed
```

The hardware notebooks need an IBM Quantum account. Provide **your own** token from
your local configuration — never commit it. The notebooks contain an empty
`TOKEN=""` placeholder; either fill it locally without committing, or save the account
once and drop the `token=` argument:

```python
from qiskit_ibm_runtime import QiskitRuntimeService
QiskitRuntimeService.save_account(channel="ibm_quantum", token=os.environ["QISKIT_IBM_TOKEN"])
service = QiskitRuntimeService()          # reads the saved account
```

A token that appeared in this repository's history has been replaced by
`<IBM_QUANTUM_TOKEN>`. The four 127-qubit backends used in 2024 (Brisbane, Kyoto,
Osaka, Sherbrooke) may since have been retired; use any available backend instead.
