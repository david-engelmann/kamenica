"""Minimal quickstart for kamenica rational inattention compression & persuasion auditing."""

from __future__ import annotations

import kamenica


def main() -> None:
    prior = [0.70, 0.20, 0.10]
    payoffs = [
        [12.0, -8.0, -45.0],
        [3.0, 8.0, -5.0],
        [0.0, 1.0, 6.0],
        [2.8, 7.8, -5.2],
    ]
    compiler = kamenica.InattentionCompiler(prior, payoffs, info_cost_per_nat=2.5)
    ch = compiler.compile()
    print(
        f"Active actions: {ch.active_actions} | MI: {ch.mutual_information_bits:.3f} bits | "
        f"Net welfare: {ch.net_attentional_welfare:.3f}"
    )

    kg = kamenica.solve_binary_persuasion(prior=0.30, receiver_threshold=0.50)
    print(
        f"Kamenica-Gentzkow approval: {kg.persuaded_approval_rate:.2f} "
        f"(vs honest {kg.honest_approval_rate:.2f})"
    )


if __name__ == "__main__":
    main()
