# Built-in modules
import math

# Imports from Qiskit
from qiskit import QuantumCircuit
from qiskit.circuit.library import GroverOperator, MCMT, ZGate
from qiskit.visualization import plot_distribution
from qiskit.providers.basic_provider import BasicProvider
from qiskit_ibm_runtime import QiskitRuntimeService
from qiskit_ibm_runtime import SamplerV2 as Sampler
from qiskit.circuit.library import MCXGate
import numpy as np

def find(qubit, qc):
    nb_qubits = len(qubit)
    gate = MCXGate(nb_qubits)
    set_indexes = []
    for i, b in enumerate(qubit):
        if b == "0":
            qc.x(i)
            set_indexes.append(i)
    qc.append(gate, range(nb_qubits + 1))
    for i in set_indexes:
        qc.x(i)
    return qc

qc = find("011", QuantumCircuit(4))

qc.draw(output="mpl", style="iqp")