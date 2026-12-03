<div align="center">

![kamenica, rational inattention and persuasion auditing](./assets/banner.jpg)

# kamenica

kamenica picks the cheapest signal an agent can send that still lets the receiver act well, by solving the rational inattention channel with Blahut-Arimoto, and it audits observed summaries for Bayesian persuasion.

[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square&logo=rust)](./crates/kamenica/src/lib.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-F59E0B?style=flat-square)](./LICENSE)

</div>

---

## 30-second run

From a clone, with a Rust toolchain installed:

```bash
cargo run -p kamenica --example quickstart
```

Output:

```text
Active signals: [0, 1, 2] | MI: 1.050 bits | Net welfare: 8.635
Kamenica-Gentzkow approval rate: 0.60 (vs honest 0.30)
Sender persuasion gain: +0.30 | Receiver info loss: 2.97
```

The first line compiles the optimal channel for a three-state, four-action problem at an attention price of 2.5 per nat. One of the four actions drops out, and the channel carries 1.050 bits. The second line solves binary persuasion with prior 0.30 and approval threshold 0.50, so selective disclosure doubles the approval rate. The third line audits an observed summarizer table and reports how much the sender gained over full disclosure and how much the receiver lost.

To sweep the attention price and print the duality gap that certifies each channel:

```bash
cargo run -p kamenica --example frontier
```

```text
kappa   bits    gross    net      gap        active
0.25    1.157   10.600   10.400   0.00e0     3
1.00    1.155   10.599   9.798    0.00e0     3
2.50    1.050   10.455   8.635    0.00e0     3
10.00   0.319   7.729    5.520    0.00e0     3
40.00   0.025   4.289    3.595    1.33e-15   2
```

![kamenica rational inattention money shot](./assets/money-shot.svg)

![kamenica live terminal session](./assets/demo.svg)

---

## Scope

| Surface | What it does | Entry point |
| :--- | :--- | :--- |
| Channel compiler | Solves the Sims and Matejka-McKay rational inattention channel for a prior, a payoff matrix, and a price per nat of information | `InattentionCompiler::compile` |
| Frontier sweep | Compiles the optimal channel at each of several attention prices and returns summary points | `InattentionCompiler::frontier` |
| Duality certificate | Bounds how far a returned channel can be from optimal, zero at the fixed point | `OptimalChannel::duality_gap` |
| Persuasion solver | Closed-form Kamenica-Gentzkow optimum for a binary state and an approval threshold | `solve_binary_persuasion` |
| Disclosure audit | Measures informativeness, prior drift, receiver loss, and sender gain from an observed signal by state count table | `audit_disclosure` |
| Snapshots | Binary save and load of a compiler configuration | `to_bytes`, `from_bytes` |
| Python bindings | The same API as a PyO3 extension module | `crates/kamenica-py` |

| Out of scope | Notes |
| :--- | :--- |
| Continuous states or actions | Inputs are finite prior vectors and payoff matrices |
| Learning payoffs or priors | Callers supply them, the library does not estimate them |
| Persuasion with more than two states | `solve_binary_persuasion` is binary only, `audit_disclosure` handles any finite table |
| Network, async, or unsafe code | The core crate depends on `serde` and `thiserror` only and forbids `unsafe` |

---

## Installation

`kamenica` is not published to crates.io or PyPI yet, so `cargo add kamenica` and `pip install kamenica` do not work today. Both packages install from this repository.

Rust, as a git dependency in your `Cargo.toml`:

```toml
[dependencies]
kamenica = { git = "https://github.com/david-engelmann/kamenica" }
```

Python, built from source with a Rust toolchain installed:

```bash
python3 -m venv .venv
./.venv/bin/pip install "kamenica @ git+https://github.com/david-engelmann/kamenica#subdirectory=crates/kamenica-py"
```

---

## Benchmark

300 telemetry channels with 12 states and 16 actions. Reproduce with `./.venv/bin/python benchmarks/bench_persuasion_audit.py` after the Python setup in [docs/benchmark.md](./docs/benchmark.md).

```text
kamenica Rational-Inattention Channel Benchmark (300 workloads, 12 states x 16 actions)
Runtime: 169.41 ms | Avg active vocabulary: 4.15 / 16 signals
Wall time: 614.08 ms (incl. baselines & data generation)
------------------------------------------------------------------------------------
Channel Policy                Avg Info (bits)   Bit Reduction    Mean Net Welfare
------------------------------------------------------------------------------------
kamenica (Blahut-Arimoto)               1.957           43.1%              19.903
Blind 3-Bin Coarsening                  1.558           54.7%               8.883
Raw Full-State Telemetry                3.440            0.0%              15.440
------------------------------------------------------------------------------------
Mean duality gap over 300 channels: 5.447e-16
Rate-utility frontier (workload 0):
   kappa  Info (bits)  Gross Utility   Net Welfare   Duality Gap
    0.25       2.1920        26.2045       25.8246     0.000e+00
    0.50       2.0962        26.1797       25.4532     0.000e+00
    1.00       1.9914        26.1312       24.7508     0.000e+00
    2.00       1.9914        26.1312       23.3705     0.000e+00
    4.50       1.9883        26.1225       19.9206     0.000e+00
    9.00       1.8254        25.2789       13.8917     0.000e+00
   18.00       1.0378        17.9159        4.9670     1.776e-15
```

<!-- bench-provenance:start -->
> **Library time:** median **169.41 ms** (IQR 167.66 to 190.48 ms) over 5 runs · wall time 728.63 ms · AMD EPYC 9D25 (shared VM) · rustc 1.91.1 · Python 3.12.3 · outcome lines verified identical across all runs · [raw results](./benchmarks/results/latest.json)
<!-- bench-provenance:end -->

---

## Sibling libraries

Each library implements one mechanism for one decision an agent system makes repeatedly.

| Library | Mechanism |
| :--- | :--- |
| [`chow`](https://github.com/david-engelmann/chow) | Costly state verification and spot-audit scheduling |
| [`wald`](https://github.com/david-engelmann/wald) | Anytime-valid betting e-processes, confidence sequences, and drift detectors |
| [`brierbook`](https://github.com/david-engelmann/brierbook) | Correlation-discounted judge markets and Bayesian Truth Serum |
| [`kantor`](https://github.com/david-engelmann/kantor) | Shadow-priced, dependency-closed context compilation |
| [`deror`](https://github.com/david-engelmann/deror) | Non-monetary karma clearinghouse, matching, and deadlock netting |
| [`pigou`](https://github.com/david-engelmann/pigou) | Congestion tolls and queue admission pricing |
| [`weitzman`](https://github.com/david-engelmann/weitzman) | Pandora's Box reservation prices and sequential search |
| [`harsanyi`](https://github.com/david-engelmann/harsanyi) | Counterfactual Shapley credit attribution and step pruning |
| [`vickrey`](https://github.com/david-engelmann/vickrey) | Second-score procurement auctions, VCG, and escrows |
| `kamenica` (this repo) | Rational inattention compression and persuasion auditing |
| [`walras`](https://github.com/david-engelmann/walras) | Fisher and Arrow-Debreu general equilibrium clearing |
| [`scalepan`](https://github.com/david-engelmann/scalepan) | Benchmarks the libraries above against each other on shared scenarios |

---

## Documentation

- [docs/README.md](./docs/README.md) is the index.
- [docs/channel-compiler.md](./docs/channel-compiler.md) covers the channel compiler, the frontier sweep, and the duality certificate.
- [docs/persuasion.md](./docs/persuasion.md) covers the binary persuasion solver and the disclosure audit.
- [docs/benchmark.md](./docs/benchmark.md) covers the Python setup and how to reproduce the benchmark.
- [CHANGELOG.md](./CHANGELOG.md), [CONTRIBUTING.md](./CONTRIBUTING.md), and [SECURITY.md](./SECURITY.md).

---

## License

MIT. Copyright (c) 2026 David Engelmann. See [LICENSE](./LICENSE).
