# Quantum computing notes (2023–2024)

Personal study notes written while learning quantum computing from scratch during an
exchange year at the **University of Kent** (October 2023 → April 2024). The approach is
"prove it on paper, then check it in code": derivations are written in **Markdown** or
**LaTeX** (compiled PDFs are committed next to the sources) and small circuits are built
with **Qiskit** and run on a simulator.

## Contents

| Folder | Topic |
|---|---|
| [`Algebra/Linear/`](Algebra/Linear/) | Linear algebra for quantum computing: inner product, norm, distance, angle, projection (Chap 1); linear systems and N×N matrix inversion, with a Python helper (Chap 3); subspaces and the Moore–Penrose pseudo-inverse (Chap 4); exercises and solved problems |
| [`Algebra/old/`](Algebra/old/) | Earlier drafts: Gram–Schmidt (LaTeX), ℝⁿ vs ℂⁿ |
| [`QBitNormalization.md`](QBitNormalization.md) | Normalising a qubit state |
| [`Gates/`](Gates/) | Single-qubit gates X, Y, Z, H in Qiskit; `QGates.md`; proof that **HXH = Z**; tensor-product rules; Hadamard on two qubits and chained gates; oracles |
| [`Tensor/`](Tensor/) | Simplifying tensor-product expressions |
| [`2QBit/`](2QBit/) | A two-qubit circuit worked out by hand, then simulated |
| [`States/BellStates/`](States/BellStates/) | Building Bell states, and the inverse circuit that maps them back to the computational basis |
| [`QuantumParallelism/`](QuantumParallelism/) | Proofs of the **Deutsch** and **Deutsch–Jozsa** algorithms |
| [`QuantumTeleporation/`](QuantumTeleporation/) | The **quantum teleportation** protocol written out step by step |
| [`FredMagniez.md`](FredMagniez.md) | Reading list and notes from a quantum-algorithms course (in French) |

Most PDFs (`*.pdf`) are the compiled versions of the `.tex` files beside them.

## Running the Qiskit snippets

The scripts were written for the Qiskit 0.4x API (`qiskit.Aer`, `qiskit.execute`), which
has since been removed; they need an older Qiskit or a small port to run today.

```bash
python -m venv .venv && . .venv/bin/activate
pip install "qiskit<1.0" qiskit-aer
python Gates/HadamarGate/main.py
```

Nothing here needs real hardware. If you want to try IBM Quantum, provide **your own**
token through your local configuration — for example
`QiskitRuntimeService.save_account(channel="ibm_quantum", token=...)` once, or an
environment variable — and never commit it. (A token that appeared in an early commit
has been replaced in history by `<IBM_QUANTUM_TOKEN>`.)

Commits from 14 October 2023 to 9 April 2024.
