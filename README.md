<div align="center">

![kamenica — Rational Inattention & Persuasion Auditing](./assets/banner.jpg)

# kamenica

**Rational inattention Blahut–Arimoto telemetry compression and Kamenica–Gentzkow (2011) Bayesian persuasion selective-disclosure auditing.**

[![Crates.io](https://img.shields.io/crates/v/kamenica.svg?style=flat-square&logo=rust)](https://crates.io/crates/kamenica)
[![PyPI](https://img.shields.io/pypi/v/kamenica.svg?style=flat-square&logo=python&logoColor=white)](https://pypi.org/project/kamenica/)
[![Python 3.9+](https://img.shields.io/badge/python-3.9%2B%20(abi3)-3776AB?style=flat-square&logo=python&logoColor=white)](https://pypi.org/project/kamenica/)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square&logo=rust)](./crates/kamenica/src/lib.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-F59E0B?style=flat-square)](./LICENSE)

</div>

---

## Why `kamenica` Exists

Inter-agent communication suffers from two dual information-theoretic pathologies:
1. **Information Overload (Sims 2003):** Subagents dump verbose JSON state into an orchestrator that only chooses among 4 actions, burning context budget on decision-irrelevant entropy.
2. **Sycophantic Coarsening (Kamenica & Gentzkow 2011):** Goal-conditioned subagents selectively pool borderline failures onto `"looks_good"` summaries so the receiver's posterior lands just above its approval threshold $\tau$ — inflating unsafe approvals without ever telling a literal falsehood.

`kamenica` solves the exact **Matějka–McKay / Blahut–Arimoto compressed action channel** (`InattentionCompiler`) and audits empirical subagent summaries for both prior-fabrication drift and Bayes-plausible persuasion rent (`audit_disclosure`, `solve_binary_persuasion`).

![kamenica rational inattention money shot](./assets/money-shot.svg)

---

## Live Terminal Session

![kamenica live terminal session](./assets/demo.svg)

---

## Installation

### Python (`PyPI` — prebuilt `abi3` wheels)

```bash
pip install kamenica
# or with uv:
uv add kamenica
```

### Rust (`crates.io` — zero Python dependencies)

```bash
cargo add kamenica
```

---

## Benchmark: 300 Telemetry Compression Channels (`12 x 16`)

Reproduce locally with `./.venv/bin/python benchmarks/bench_persuasion_audit.py`:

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
> **Library time:** median **169.41 ms** (IQR 167.66–190.48 ms) over 5 runs · wall time 728.63 ms · AMD EPYC 9D25 (Muse VM, shared) · rustc 1.91.1 · Python 3.12.3 · outcome lines verified identical across all runs · [raw results](./benchmarks/results/latest.json)
<!-- bench-provenance:end -->

## Rate–Utility Frontier and Duality Certificates (0.4.0)

Every compiled channel now carries a `duality_gap` certificate: the
variational upper bound
`kappa * E[log sum_a q(a) exp(U(a, s) / kappa)]`, evaluated at the
channel's own action marginals, minus its net welfare. The bound holds
for every feasible channel, so the gap is nonnegative and vanishes at
the Blahut–Arimoto fixed point; it certifies how far the returned
channel can be from optimal. Over the 300 benchmark channels the mean
gap is at machine precision.

`frontier(kappas)` sweeps the rate–utility frontier in one call,
compiling the optimal channel at each attention price and returning
summary points (mutual information, gross and net welfare, duality
gap, active vocabulary). Mutual information and net welfare are both
non-increasing in `kappa`, running from the full-information value at
`kappa -> 0` to the no-information value at `kappa -> infinity`.

```rust
let points = InattentionCompiler::frontier(prior, payoffs, &[0.25, 1.0, 4.5], 600, 1e-12)?;
for p in &points {
    println!("kappa={:.2} bits={:.3} net={:.3} gap={:.2e}",
        p.kappa, p.mutual_information_bits, p.net_attentional_welfare, p.duality_gap);
}
```

```python
for p in kamenica.frontier(prior, payoffs, [0.25, 1.0, 4.5]):
    print(p.kappa, p.mutual_information_bits, p.net_attentional_welfare, p.duality_gap)
```

---

## The Agent Economics Suite

| Library | Mechanism | Production Problem Solved |
| :--- | :--- | :--- |
| [**`chow`**](https://github.com/david-engelmann/chow) | Costly State Verification & Bellman Cascades | Routes noisy inspection tiers & Stackelberg spot audits (`-75.0%` cost vs. static cutoff). |
| [**`wald`**](https://github.com/david-engelmann/wald) | Anytime-Valid Betting E-Processes & A/B | Sequential evals, drift detectors & `e-BH` FDR (`-63.6%` samples, valid $\alpha \le 5\%$). |
| [**`brierbook`**](https://github.com/david-engelmann/brierbook) | Cholesky Correlation LMSR & Truth Serum | Discounts correlated LLM judge clones + small-$N$ RBTS (`82.2%` vs. `63.0%` majority vote). |
| [**`kantor`**](https://github.com/david-engelmann/kantor) | Picard Min-Cut & Shadow-Price Context Compiler | Exact DAG ancestor closures with KV-cache & spam pricing (`100.3%` util @ `19.0%` cost). |
| [**`deror`**](https://github.com/david-engelmann/deror) | Karma Clearinghouse, Bundles & Cycle Netting | Non-monetary Gale-Shapley / Walrasian locks & deadlock swaps (`1.0 ep` p99, `0` lockouts). |
| [**`pigou`**](https://github.com/david-engelmann/pigou) | EIP-1559 Congestion Tolls & Naor Admission | Multi-resource token base-fees & queue tolls (`0` HTTP 429 storms, live `kantor` $\lambda_t$). |
| [**`weitzman`**](https://github.com/david-engelmann/weitzman) | Pandora's Box Optimal Sequential Search | Exact reservation-price Best-of-$N$ & DAG probing (`>55%` compute saved vs. fixed Best-of-$N$). |
| [**`harsanyi`**](https://github.com/david-engelmann/harsanyi) | Counterfactual DAG Shapley & Agent Pruning | Order-ideal Harsanyi attribution, synergy matrices & deadweight subagent pruning. |
| [**`vickrey`**](https://github.com/david-engelmann/vickrey) | Second-Score Auctions, VCG & Escrows | Multi-attribute subagent procurement & Holmström–Laffont anti-shirking bonds. |
| **`kamenica`** *(this repo)* | Rational Inattention & Persuasion Auditing | Blahut–Arimoto telemetry compression & selective-disclosure sycophancy detection. |
| [**`walras`**](https://github.com/david-engelmann/walras) | Fisher DRF & Arrow–Debreu General Equilibrium | Multi-resource Eisenberg–Gale / Leontief DRF shadow prices & 11-crate full-stack clearing. |

---

## License

MIT License — Copyright (c) 2026 David Engelmann. See [LICENSE](./LICENSE).
