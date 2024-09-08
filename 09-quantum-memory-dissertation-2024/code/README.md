# Code for Master Thesis

## Description

The goal of this folder is to explain a theorical quantum database architecture with already existing algorithms such as grover search.

## Requirements

This is the python library used

matplotlib==3.9.2
qiskit==1.1.2
qiskit-ibm-runtime==0.27.1
pylatexenc==2.10

## Theorical conception

It works using mutliple nodes that contains a part of the whole database.
Each file is a state, a node is a superposition of state.
You can check if a file is in a node by using a Toffoli gate.
You can get a file by using a grover search.

You can find the theorical implementation in [this file](qdb.ipynb)

## Today application

With today quantum computers it's hard to implement this kind of database. The main problem is the reliability of our computers as you can see in [this folder](ibm_benchmark), the probability of finding the good state is really close to random

All the benchmarks shows that there is a strict limit of 4 qubits. When we are using 4 qubits or more the real world results are close to random. Theorically you can run it without this limitation.

## Limitations

There is some limitation to this architecture.
- The collapse of the node states to find and get the file, you need to create a new state once it's used.
- The grover algorithm which is fast but not as you may want a quantum search to be. But for now there is not really better searching algoritm.

## Possible improvements

- There is some improvements to searching algorithms, you can find some new algorigthm that claims to be better than classical grover (here)[https://www.nature.com/articles/s41534-023-00794-6]
- Possibility to merge all states to have some program running right after, because you have the toffoli gate that marks the states that you are looking for you can apply some modifications only on the interesting states.
- Error Correction Integration, implementing quantum error correction codes could help mitigate the high error rates of current quantum computers, thereby improving the reliability of the quantum database. This would involve using error-correcting codes to protect quantum information from decoherence and other quantum noise.
- Hybrid Quantum-Classical Architecture, Consider integrating classical preprocessing or post-processing steps in the quantum database architecture. Classical algorithms can optimize certain tasks, such as data preparation or result validation, thus reducing the overall computational load on the quantum system
