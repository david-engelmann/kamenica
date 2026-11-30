"""Benchmark: 300 12-state x 16-action telemetry channels + sycophantic summarizer audit.

Compares:
  1. `kamenica` (Rational Inattention Blahut–Arimoto compressed action channel)
  2. Raw Uncompressed Telemetry Dump (transmits full state entropy H(Theta) at shadow cost kappa)
  3. Uniform K-Bin Coarsening (decision-blind state bucketing)
"""

from __future__ import annotations

import math
import time

import kamenica


def splitmix64(x: int) -> int:
    x = (x + 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF
    x = ((x ^ (x >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
    x = ((x ^ (x >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
    return (x ^ (x >> 31)) & 0xFFFFFFFFFFFFFFFF


def u01(seed: int) -> float:
    return (splitmix64(seed) >> 11) / float(1 << 53)


def run_benchmark() -> None:
    t_wall0 = time.perf_counter()
    n_workloads = 300
    n_states = 12
    n_actions = 16
    kappa = 4.5  # shadow attention/token cost per nat of transmitted telemetry

    workloads: list[tuple[list[float], list[list[float]]]] = []
    for w in range(n_workloads):
        sb = w * 1_000 + 53
        raw_p = [0.15 + u01(sb + s) for s in range(n_states)]
        tot_p = sum(raw_p)
        prior = [p / tot_p for p in raw_p]

        # 4 genuine regime-optimal actions + 12 noisy/redundant fine-grained sub-actions
        payoffs: list[list[float]] = []
        for a in range(n_actions):
            row = []
            regime = a % 4
            is_redundant = a >= 4
            for s in range(n_states):
                state_regime = s // 3
                if regime == state_regime:
                    base = 24.0 + 4.0 * u01(sb + 100 + a * 31 + s)
                else:
                    base = -12.0 * abs(regime - state_regime) - 4.0 * u01(sb + 200 + a * 31 + s)
                if is_redundant:
                    base -= 1.2 + 2.5 * u01(sb + 300 + a * 31 + s)
                row.append(base)
            payoffs.append(row)
        workloads.append((prior, payoffs))

    t0 = time.perf_counter()
    channels = kamenica.compile_batch(workloads, info_cost_per_nat=kappa)
    elapsed_ms = (time.perf_counter() - t0) * 1000.0

    km_net = 0.0
    km_bits = 0.0
    km_active = 0.0
    km_gap = 0.0

    raw_net = 0.0
    raw_bits = 0.0

    coarse_net = 0.0
    coarse_bits = 0.0

    for (prior, payoffs), ch in zip(workloads, channels):
        km_net += ch.net_attentional_welfare
        km_bits += ch.mutual_information_bits
        km_active += len(ch.active_actions)
        km_gap += ch.duality_gap

        # Baseline 2: Raw full-state telemetry dump pays kappa * H(Theta)
        raw_bits += ch.state_entropy_nats / math.log(2.0)
        raw_net += ch.full_info_utility - kappa * ch.state_entropy_nats

        # Baseline 3: Decision-blind 3-bin contiguous state coarsening ({0..3}, {4..7}, {8..11})
        counts = [[0] * n_states for _ in range(3)]
        for s in range(n_states):
            b = s // 4
            counts[b][s] = int(round(prior[s] * 100_000))
        aud = kamenica.audit_disclosure(counts, payoffs, payoffs)
        coarse_bits += aud.mutual_information_nats / math.log(2.0)
        coarse_net += aud.receiver_realized_utility - kappa * aud.mutual_information_nats
    bit_reduction = 100.0 * (1.0 - km_bits / raw_bits)
    wall_ms = (time.perf_counter() - t_wall0) * 1000.0

    print(
        f"kamenica Rational-Inattention Channel Benchmark ({n_workloads} workloads, 12 states x 16 actions)\n"
        f"Runtime: {elapsed_ms:.2f} ms | Avg active vocabulary: {km_active / n_workloads:.2f} / {n_actions} signals\n"
        f"Wall time: {wall_ms:.2f} ms (incl. baselines & data generation)\n"
        f"------------------------------------------------------------------------------------\n"
        f"{'Channel Policy':<28} {'Avg Info (bits)':>16} {'Bit Reduction':>15} {'Mean Net Welfare':>19}\n"
        f"------------------------------------------------------------------------------------\n"
        f"{'kamenica (Blahut-Arimoto)':<28} {km_bits / n_workloads:>16.3f} {bit_reduction:>14.1f}% {km_net / n_workloads:>19.3f}\n"
        f"{'Blind 3-Bin Coarsening':<28} {coarse_bits / n_workloads:>16.3f} {100.0 * (1.0 - coarse_bits / raw_bits):>14.1f}% {coarse_net / n_workloads:>19.3f}\n"
        f"{'Raw Full-State Telemetry':<28} {raw_bits / n_workloads:>16.3f} {'0.0%':>15} {raw_net / n_workloads:>19.3f}\n"
        f"------------------------------------------------------------------------------------"
    )

    # Phase 2: duality-gap certificate summary + rate-utility frontier
    # sweep on the first workload.
    print(f"Mean duality gap over {n_workloads} channels: {km_gap / n_workloads:.3e}")
    sweep_kappas = [0.25, 0.5, 1.0, 2.0, 4.5, 9.0, 18.0]
    points = kamenica.frontier(workloads[0][0], workloads[0][1], sweep_kappas)
    print("Rate-utility frontier (workload 0):")
    print(f"{'kappa':>8} {'Info (bits)':>12} {'Gross Utility':>14} {'Net Welfare':>13} {'Duality Gap':>13}")
    for p in points:
        print(
            f"{p.kappa:>8.2f} {p.mutual_information_bits:>12.4f} "
            f"{p.expected_gross_utility:>14.4f} {p.net_attentional_welfare:>13.4f} "
            f"{p.duality_gap:>13.3e}"
        )


if __name__ == "__main__":
    run_benchmark()
