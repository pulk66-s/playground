import numpy as np
from qiskit.quantum_info.operators import Operator
from qiskit import QuantumCircuit


def x_gate_oracle(circ, mark):
    l = list(mark)
    gate = ""
    for n in range(0, len(l)):
        if l[n] == "0":
            circ.x(n)
    return circ


def ccy(qc, qubits=[0, 1, 2]):
    q0, q1, q2 = qubits
    qc.ry(np.pi / 4, q2)
    qc.cx(q1, q2)
    qc.ry(np.pi / 4, q2)
    qc.cx(q0, q2)
    qc.ry(-np.pi / 4, q2)
    qc.cx(q1, q2)
    qc.ry(-np.pi / 4, q2)
    return qc


def ccydag(qc, qubits=[0, 1, 2]):
    q0, q1, q2 = qubits
    qc.ry(np.pi / 4, q2)
    qc.cx(q1, q2)
    qc.ry(np.pi / 4, q2)
    qc.cx(q0, q2)
    qc.ry(-np.pi / 4, q2)
    qc.cx(q1, q2)
    qc.ry(-np.pi / 4, q2)
    return qc


def ccz(qc, qubits=[0, 1, 2]):
    q0, q1, q2 = qubits
    qc.tdg([q0, q1, q2])
    qc.cx(q0, q1)
    qc.cx(q1, q2)
    qc.tdg(q2)
    qc.cx(q0, q1)
    qc.cx(q1, q2)
    qc.t(q2)
    qc.cx(q0, q1)
    qc.t(q1)
    qc.cx(q1, q2)
    qc.t(q2)
    qc.cx(q0, q1)
    qc.cx(q1, q2)

    return qc


def cccz(qc, qubits=[0, 1, 2, 3, 4]):
    qc = ccy(qc, qubits=[0, 1, 2])
    qc = ccz(qc, qubits=[2, 3, 4])
    qc = ccydag(qc, qubits=[0, 1, 2])
    return qc


# Note use qubit choice [0,2,3,1,5,6] for I-type architecture
def grover_4q_circuit(mark, rep):
    circ = QuantumCircuit(5)
    circ.h([0, 1, 3, 4])
    circ.barrier()

    for i in range(0, rep):
        # oracle
        circ = x_gate_oracle(circ, mark[0:2] + "1" + mark[2::])  # skip the 3rd qubit
        circ.barrier()
        circ = cccz(circ, qubits=[0, 1, 2, 3, 4])
        circ.barrier()
        circ = x_gate_oracle(circ, mark[0:2] + "1" + mark[2::])  # skip the 3rd qubit
        circ.barrier()

        # amplitude inversion
        circ.barrier()
        circ.h([0, 1, 3, 4])
        circ.barrier()
        circ = x_gate_oracle(circ, "00100")  # skip the 4th qubit

        circ.barrier()
        circ = cccz(circ, qubits=[0, 1, 2, 3, 4])
        circ.barrier()
        circ = x_gate_oracle(circ, "00100")  # skip the 4th qubit
        circ.barrier()
        circ.h([0, 1, 3, 4])

    # circ.measure_all()
    return circ
