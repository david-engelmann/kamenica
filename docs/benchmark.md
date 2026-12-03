# Python setup and benchmark

## Build the extension

From a clone, with Python 3.9 or later and a Rust toolchain:

```bash
python3 -m venv .venv
./.venv/bin/pip install maturin
./.venv/bin/maturin develop --release --manifest-path crates/kamenica-py/Cargo.toml
./.venv/bin/python examples/quickstart.py
```

The last command prints:

```text
Active actions: [0, 1, 2] | MI: 1.050 bits | Net welfare: 8.635
Kamenica-Gentzkow approval: 0.60 (vs honest 0.30)
```

## Reproduce the benchmark

```bash
./.venv/bin/python benchmarks/bench_persuasion_audit.py
```

The script generates 300 seeded problems with 12 states and 16 actions and compares three policies.

| Policy | What it sends |
| :--- | :--- |
| kamenica (Blahut-Arimoto) | The optimal channel at the workload's attention price |
| Blind 3-Bin Coarsening | The state bucketed into three bins without regard to payoffs |
| Raw Full-State Telemetry | The full state, paying for its whole entropy |

Every outcome line (bits, reduction, net welfare, duality gap, and the frontier table) is deterministic and should match the README exactly. The runtime and wall time lines depend on the machine. The README provenance block records the machine and toolchain behind its timings, and [benchmarks/results/latest.json](../benchmarks/results/latest.json) holds the raw runs.
