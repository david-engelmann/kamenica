<div align="center">

![kamenica, compact telemetry signals and framing audits](https://raw.githubusercontent.com/david-engelmann/kamenica/main/assets/banner.jpg)

# kamenica

**Compress agent telemetry and audit misleading summaries using rational inattention and Bayesian persuasion**

[![CI](https://github.com/david-engelmann/kamenica/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/kamenica/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/kamenica?style=flat-square&color=F59E0B)](https://crates.io/crates/kamenica)
[![docs.rs](https://img.shields.io/docsrs/kamenica?style=flat-square)](https://docs.rs/kamenica)
[![PyPI](https://img.shields.io/pypi/v/kamenica?style=flat-square&color=3776AB)](https://pypi.org/project/kamenica/)
[![Python 3.9+](https://img.shields.io/badge/python-3.9%2B%20(abi3)-3776AB?style=flat-square&logo=python&logoColor=white)](https://github.com/david-engelmann/kamenica/blob/main/crates/kamenica-py/pyproject.toml)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square&logo=rust)](https://github.com/david-engelmann/kamenica/blob/main/crates/kamenica/src/lib.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-F59E0B?style=flat-square)](https://github.com/david-engelmann/kamenica/blob/main/LICENSE)

[**The Problem**](#the-problem) · [**Did It Work?**](#did-it-actually-work) · [**Quickstart**](#30-second-quickstart) · [**Docs**](#install--docs)

</div>

---

## The Problem

Dumping full telemetry swamps an agent's attention budget. Blindly rounding numbers into fixed bins (`low / med / high`) throws away crucial edge distinctions (`net value 8.9` vs `15.4` raw). And when subagents summarize evidence for a gatekeeper, selective bundling can sneak bad actions past naive thresholds.

`kamenica` solves both sides: `InattentionCompiler` compresses states by keeping only distinctions that actually change downstream choices, while `audit_disclosure` measures whether a summary inflates approval rates via selective framing.

## Did It Actually Work?

**Verdict: Marginal technical Win / practical tie against regime-aligned fixed 4-bucket telemetry (`19.9032` vs `19.9014`, `+0.0018` = `+0.009%`, `+++++`); clears raw full dumps by `+4.46` (`15.4428`); Persuasion fails (`0.000`) against skeptical gatekeepers.**

![kamenica vs fixed-bucket telemetry and skeptical receiver](https://raw.githubusercontent.com/david-engelmann/kamenica/main/assets/money-shot.svg)

In the pre-registered [`scalepan` v0.5 audit](https://github.com/david-engelmann/scalepan/blob/main/docs/results.md) (5 seeds x 300 12-state x 16-action telemetry workloads at `kappa = 4.5` + `Q12` persuasion framing):

| Telemetry / Persuasion Policy | Value / Approval | Margin vs Baseline (5 Seeds) | Verdict |
| :--- | :--- | :--- | :--- |
| **Aligned Fixed 4-Bucket Telemetry** *(strongest simple)* | 19.9014 net welfare | baseline | Practical tie |
| **`kamenica` (Blahut-Arimoto channel)** | **19.9032** net welfare | **`+0.0018`** (`+0.0015` to `+0.0019`, `+++++`) | **Win** (`+0.009%`) |
| Raw Full-State Telemetry Dump | 15.4428 net welfare | **`+4.4603`** vs raw | Strong win vs raw |
| Persuasion (`prior=0.35`, **trusting** receiver `>= 0.5`) | 0.700 approval (vs 0.350 honest) | `+0.350` | Wins only if naive/trusting |
| Persuasion (`prior=0.35`, **skeptical** receiver `>= 0.6`) | **0.000** approval (vs 0.000/0.350 honest) | **`0.000`** | **Fails / Loss** if skeptical |

**Assumptions & honest takeaways:**
- **Compression gain vanishes if states already bucket cleanly:** When a simple fixed 4-bucket discretization aligns with underlying action regimes, `kamenica` adds only `+0.0018` (`0.009%`) over fixed binning; its real `+4.46` lift is against transmitting uncompressed raw states at high `kappa`.
- **Persuasion fragility (`Q12`):** Bayesian persuasion increases approval (`0.70` vs `0.35`) *only* when the receiver approves at exact indifference (`0.50`). Any receiver requiring a `+0.10` safety margin rejects `100%` of recommendations (`0.000`).

## 30-Second Quickstart

```sh
pip install kamenica   # Python 3.9+ (prebuilt wheels)
cargo add kamenica   # Rust
```

**Rust:**

```sh
git clone https://github.com/david-engelmann/kamenica
cd kamenica
cargo run -q -p kamenica --example quickstart
```

Output:

```text
Active signals: [0, 1, 2] | MI: 1.050 bits | Net welfare: 8.635
Kamenica-Gentzkow approval rate: 0.60 (vs honest 0.30)
Sender persuasion gain: +0.30 | Receiver info loss: 2.97
```

**Python:**

```python
import kamenica

prior = [0.50, 0.30, 0.20]
payoffs = [[20.0, -10.0, -50.0], [5.0, 15.0, -8.0], [0.0, 2.0, 12.0]]
channel = kamenica.InattentionCompiler(prior, payoffs, info_cost_per_nat=0.25).compile()
print(channel.active_actions, round(channel.mutual_information_nats, 3))

persuasion = kamenica.solve_binary_persuasion(prior=0.30, receiver_threshold=0.50)
print(persuasion.persuaded_approval_rate)  # 0.60 vs 0.30 honest
```

<details>
<summary>Terminal session recording</summary>

![kamenica live terminal session](https://raw.githubusercontent.com/david-engelmann/kamenica/main/assets/demo.svg)

</details>

## Install & Docs

**Rust** (`crates/kamenica`):

```sh
cargo add kamenica
```

Or in `Cargo.toml`:

```toml
[dependencies]
kamenica = "0.4"
```

**Python 3.9+** (`crates/kamenica-py`):

```sh
pip install kamenica
```

Prebuilt wheels for Linux (`x86_64`, `aarch64`), macOS (`x86_64`, `aarch64`), and Windows (`x64`) are also attached to [GitHub Releases](https://github.com/david-engelmann/kamenica/releases/latest). Or build from source:

```sh
python3 -m venv .venv
./.venv/bin/pip install maturin
./.venv/bin/maturin develop --release --manifest-path crates/kamenica-py/Cargo.toml
```

**Documentation:**
- [Channel compiler](https://github.com/david-engelmann/kamenica/blob/main/docs/channel-compiler.md): How action-aware telemetry compression works
- [Persuasion & framing audits](https://github.com/david-engelmann/kamenica/blob/main/docs/persuasion.md): Auditing selective disclosure against trusting vs skeptical judges
- [Benchmark notes](https://github.com/david-engelmann/kamenica/blob/main/docs/benchmark.md): 300-workload rate-utility curve details
- [Benchmark JSON](https://github.com/david-engelmann/kamenica/blob/main/benchmarks/results/latest.json): Measured compression and persuasion numbers

## The Agent Economics Suite

| Library | What it does |
| :--- | :--- |
| [`chow`](https://github.com/david-engelmann/chow) | Decide when to trust, verify, or block agent actions using tiered verification thresholds and spot audits |
| [`wald`](https://github.com/david-engelmann/wald) | Early stopping for AI evals and drift monitors using anytime-valid sequential e-processes |
| [`brierbook`](https://github.com/david-engelmann/brierbook) | Aggregate AI judge scores using Brier scoring, correlation discounting, and Bayesian Truth Serum |
| [`kantor`](https://github.com/david-engelmann/kantor) | Pack high-value chunks into an LLM context budget using shadow pricing, dependency closure, and deduplication |
| [`deror`](https://github.com/david-engelmann/deror) | Schedule shared locks across AI agents using karma credits, stable matching, and deadlock cycle netting |
| [`pigou`](https://github.com/david-engelmann/pigou) | Prevent 429 retry storms across AI agent fleets using priority admission and dynamic congestion pricing |
| [`weitzman`](https://github.com/david-engelmann/weitzman) | Order model and tool calls and stop early using Weitzman's Pandora's Box reservation prices |
| [`harsanyi`](https://github.com/david-engelmann/harsanyi) | Attribute credit and prune deadweight steps in multi-agent DAGs using Shapley values |
| [`vickrey`](https://github.com/david-engelmann/vickrey) | Pick the best agent bid and verify delivery using truthful VCG auctions and refundable deposits |
| **`kamenica`** *(this repo)* | Compress agent telemetry and audit misleading summaries using rational inattention and Bayesian persuasion |
| [`walras`](https://github.com/david-engelmann/walras) | Allocate shared GPU, token, and review budgets across agent teams using Fisher market equilibrium |
| [`cambist`](https://github.com/david-engelmann/cambist) | Unified v1.0.0 umbrella crate (`cargo add cambist`, `pip install cambist`), 6-stage `ClearingFloor`, and [live WASM playground](https://david-engelmann.github.io/cambist/) |
| [`scalepan`](https://github.com/david-engelmann/scalepan) | Pre-registered benchmark suite and [static empirical report site](https://david-engelmann.github.io/scalepan/) comparing agent-economics libraries against strong simple baselines on shared random streams |

## License

MIT. Copyright (c) 2026 David Engelmann. See [LICENSE](https://github.com/david-engelmann/kamenica/blob/main/LICENSE).
