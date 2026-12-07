<div align="center">

![kamenica, compact telemetry signals and framing audits](./assets/banner.jpg)

# kamenica

**Compress noisy environment state into compact messages tuned for the downstream decision, and audit whether another agent is framing results misleadingly.**

[![CI](https://github.com/david-engelmann/kamenica/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/kamenica/actions/workflows/ci.yml)
[![Python 3.9+](https://img.shields.io/badge/python-3.9%2B%20(abi3)-3776AB?style=flat-square&logo=python&logoColor=white)](./crates/kamenica-py/pyproject.toml)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square&logo=rust)](./crates/kamenica/src/lib.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-F59E0B?style=flat-square)](./LICENSE)

[**The Problem**](#the-problem) · [**Did It Work?**](#did-it-actually-work) · [**Quickstart**](#30-second-quickstart) · [**Docs**](#install--docs)

</div>

---

## The Problem

Dumping full telemetry swamps an agent's attention budget. Blindly rounding numbers into fixed bins (`low / med / high`) throws away crucial edge distinctions (`net value 8.9` vs `15.4` raw). And when subagents summarize evidence for a gatekeeper, selective bundling can sneak bad actions past naive thresholds.

`kamenica` solves both sides: `InattentionCompiler` compresses states by keeping only distinctions that actually change downstream choices, while `audit_disclosure` measures whether a summary inflates approval rates via selective framing.

## Did It Actually Work?

**Yes on telemetry compression (-43.1% bits at +29% net value); persuasion gain depends strictly on whether the gatekeeper is trusting or skeptical.**

![kamenica telemetry compression and persuasion audit](./assets/money-shot.svg)

| Signal Policy (300 12-state x 16-action tasks) | Signal Size | Bit Savings | Mean Net Value |
| :--- | :--- | :--- | :--- |
| **`kamenica` (action-aware)** | **1.96 bits** *(4.15 signals)* | **-43.1%** | **19.90** |
| Raw Full-State Telemetry | 3.44 bits | 0.0% | 15.44 |
| Blind 3-Bin Rounding | 1.56 bits | -54.7% | 8.88 |

**When it helps vs. when it does not (`scalepan` Q12):**
- **Compression wins reliably:** Prunes dominated/irrelevant distinctions cleanly down to machine precision (`duality gap ~ 5e-16`), raising net value above both raw dumps and blind binning whenever reading telemetry has a cost.
- **Framing audit insight (`scalepan` Q12):** At prior `0.35` (threshold `0.50`), selective bundling lifts approval from `0.35` to `0.70` if a gatekeeper approves right at threshold (`trusting`), but drops straight to `0.00` if the gatekeeper demands a `+0.10` safety margin (`skeptical`).

## 30-Second Quickstart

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

![kamenica live terminal session](./assets/demo.svg)

</details>

## Install & Docs

**Rust** (`crates/kamenica`):

```toml
[dependencies]
kamenica = { git = "https://github.com/david-engelmann/kamenica" }
```

**Python 3.9+** (`crates/kamenica-py`):

```sh
python3 -m venv .venv
./.venv/bin/pip install maturin
./.venv/bin/maturin develop --release --manifest-path crates/kamenica-py/Cargo.toml
```

**Documentation:**
- [Channel compiler](./docs/channel-compiler.md): How action-aware telemetry compression works
- [Persuasion & framing audits](./docs/persuasion.md): Auditing selective disclosure against trusting vs skeptical judges
- [Benchmark notes](./docs/benchmark.md): 300-workload rate-utility curve details
- [Benchmark JSON](./benchmarks/results/latest.json): Measured compression and persuasion numbers

## The Agent Economics Suite

| Library | What it does |
| :--- | :--- |
| [`chow`](https://github.com/david-engelmann/chow) | Route each agent action to the cheapest check that pays for itself |
| [`wald`](https://github.com/david-engelmann/wald) | Stop eval runs early without inflating false alarms |
| [`brierbook`](https://github.com/david-engelmann/brierbook) | Combine multiple AI judges while down-weighting correlated clones |
| [`kantor`](https://github.com/david-engelmann/kantor) | Pack the highest-value context into a token budget while cutting duplicates and broken deps |
| [`deror`](https://github.com/david-engelmann/deror) | Share scarce locks across agents without starvation or circular deadlocks |
| [`pigou`](https://github.com/david-engelmann/pigou) | Prioritize high-value agent requests during traffic spikes to stop 429 retry storms |
| [`weitzman`](https://github.com/david-engelmann/weitzman) | Order expensive model/tool calls and stop once you have a good-enough answer |
| [`harsanyi`](https://github.com/david-engelmann/harsanyi) | Measure which workflow steps actually earn their cost and prune deadweight |
| [`vickrey`](https://github.com/david-engelmann/vickrey) | Pick subagent contractors using second-score auctions and anti-shirking escrows |
| **`kamenica`** *(this repo)* | Compress noisy telemetry into compact signals and audit framing bias |
| [`walras`](https://github.com/david-engelmann/walras) | Balance shared GPU, context, and reviewer budgets across competing agent teams |
| [`scalepan`](https://github.com/david-engelmann/scalepan) | Pre-registered benchmark suite showing where each library beats simple baselines and where it does not |

## License

MIT. Copyright (c) 2026 David Engelmann. See [LICENSE](./LICENSE).
