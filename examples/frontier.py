"""Sweep the rate-utility frontier, the Python port of the Rust frontier example.

For each attention price kappa, prints the information the optimal channel
uses, its gross and net utility, the duality-gap certificate, and how many
actions stay active.
"""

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
    points = kamenica.frontier(prior, payoffs, [0.25, 1.0, 2.5, 10.0, 40.0], max_iter=600, tol=1e-12)
    print("kappa   bits    gross    net      gap        active")
    for p in points:
        print(
            f"{p.kappa:<7.2f} {p.mutual_information_bits:<7.3f} {p.expected_gross_utility:<8.3f} "
            f"{p.net_attentional_welfare:<8.3f} {p.duality_gap:<10.2e} {p.active_actions}"
        )


if __name__ == "__main__":
    main()
