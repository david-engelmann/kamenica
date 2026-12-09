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

**Yes on telemetry compression (-43.1% bits at +29% net value); persuasion gain depends strictly on whether the gatekeeper is trusting or skeptical.**

![kamenica telemetry compression and persuasion audit](https://raw.githubusercontent.com/david-engelmann/kamenica/main/assets/money-shot.svg)

| Signal Policy (300 12-state x 16-action tasks) | Signal Size | Bit Savings | Mean Net Value |
| :--- | :--- | :--- | :--- |
| **`kamenica` (action-aware)** | **1.96 bits** *(4.15 signals)* | **-43.1%** | **19.90** |
| Raw Full-State Telemetry | 3.44 bits | 0.0% | 15.44 |
| Blind 3-Bin Rounding | 1.56 bits | -54.7% | 8.88 |

**When it helps vs. when it does not (`scalepan` Q12):**
- **Compression wins reliably:** Prunes dominated/irrelevant distinctions cleanly down to machine precision (`duality gap ~ 5e-16`), raising net value above both raw dumps and blind binning whenever reading telemetry has a cost.
- **Framing audit insight (`scalepan` Q12):** At prior `0.35` (threshold `0.50`), selective bundling lifts approval from `0.35` to `0.70` if a gatekeeper approves right at threshold (`trusting`), but drops straight to `0.00` if the gatekeeper demands a `+0.10` safety margin (`skeptical`).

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
| [`scalepan`](https://github.com/david-engelmann/scalepan) | Pre-registered benchmark suite comparing agent-economics libraries against strong simple baselines on shared random streams |

## License

MIT. Copyright (c) 2026 David Engelmann. See [LICENSE](https://github.com/david-engelmann/kamenica/blob/main/LICENSE).
