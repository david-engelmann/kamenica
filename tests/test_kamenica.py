"""Tests for kamenica rational inattention Blahut-Arimoto compiler & persuasion auditor."""

from __future__ import annotations

import math
import pickle

import pytest

import kamenica


def test_blahut_arimoto_compression_and_pickle() -> None:
    prior = [0.50, 0.30, 0.20]
    payoffs = [
        [20.0, -10.0, -50.0],
        [5.0, 15.0, -8.0],
        [0.0, 2.0, 12.0],
        [4.9, 14.9, -8.1],
    ]
    comp_low = kamenica.InattentionCompiler(prior, payoffs, info_cost_per_nat=0.25)
    comp_high = kamenica.InattentionCompiler(prior, payoffs, info_cost_per_nat=25.0)
    ch_low = comp_low.compile()
    ch_high = comp_high.compile()

    assert ch_low.converged and ch_high.converged
    assert ch_low.mutual_information_nats > ch_high.mutual_information_nats
    assert 3 not in ch_low.active_actions

    restored = pickle.loads(pickle.dumps(comp_low))
    assert math.isclose(
        restored.compile().net_attentional_welfare,
        ch_low.net_attentional_welfare,
        abs_tol=1e-12,
    )


def test_kamenica_gentzkow_concavification_and_disclosure_audit() -> None:
    eq = kamenica.solve_binary_persuasion(prior=0.30, receiver_threshold=0.50)
    assert math.isclose(eq.persuaded_approval_rate, 0.60, abs_tol=1e-12)
    assert math.isclose(eq.prob_recommend_given_bad, 3.0 / 7.0, abs_tol=1e-12)

    audit = kamenica.audit_disclosure(
        counts=[[400, 0], [300, 300]],
        receiver_payoffs=[[0.0, 0.0], [-9.9, 10.0]],
        sender_payoffs=[[0.0, 0.0], [1.0, 1.0]],
        reference_prior=[0.70, 0.30],
    )
    assert audit.prior_drift_tv < 1e-12
    assert math.isclose(audit.sender_persuasion_gain, 0.30, abs_tol=1e-12)
    assert audit.receiver_information_loss > 2.9

    with pytest.raises(ValueError):
        kamenica.InattentionCompiler([0.6, 0.6], [[1.0, 2.0]], info_cost_per_nat=1.0)


def test_persuasion_prior_above_threshold_pools_everything() -> None:
    eq = kamenica.solve_binary_persuasion(prior=0.6, receiver_threshold=0.5)
    assert eq.persuaded_approval_rate == 1.0
    assert eq.prob_recommend_given_bad == 1.0
    assert eq.uninformative_approval_rate == 1.0
    assert math.isclose(eq.false_approval_inflation, 0.4, abs_tol=1e-12)


def test_persuasion_posterior_sits_at_threshold() -> None:
    eq = kamenica.solve_binary_persuasion(prior=0.2, receiver_threshold=0.8)
    assert math.isclose(eq.persuaded_approval_rate, 0.25, abs_tol=1e-12)
    decomposed = 0.2 * eq.prob_recommend_given_good + 0.8 * eq.prob_recommend_given_bad
    assert math.isclose(decomposed, eq.persuaded_approval_rate, abs_tol=1e-12)
    assert math.isclose(0.2 / decomposed, 0.8, abs_tol=1e-9)


def test_persuasion_domain_errors() -> None:
    with pytest.raises(ValueError):
        kamenica.solve_binary_persuasion(prior=1.0, receiver_threshold=0.5)
    with pytest.raises(ValueError):
        kamenica.solve_binary_persuasion(prior=0.5, receiver_threshold=1.0)
    with pytest.raises(ValueError):
        kamenica.solve_binary_persuasion(prior=-0.1, receiver_threshold=0.5)
    degenerate = kamenica.solve_binary_persuasion(prior=0.0, receiver_threshold=0.5)
    assert degenerate.persuaded_approval_rate == 0.0


def test_compile_probability_consistency() -> None:
    prior = [0.5, 0.3, 0.2]
    payoffs = [[20.0, -10.0, -50.0], [5.0, 15.0, -8.0], [0.0, 2.0, 12.0]]
    ch = kamenica.InattentionCompiler(prior, payoffs, info_cost_per_nat=0.5).compile()
    for s in range(3):
        assert math.isclose(sum(ch.transition[a][s] for a in range(3)), 1.0, abs_tol=1e-9)
    for a in range(3):
        m = sum(prior[s] * ch.transition[a][s] for s in range(3))
        assert math.isclose(m, ch.action_marginals[a], abs_tol=1e-9)
    assert ch.no_info_utility <= ch.expected_gross_utility + 1e-9
    assert ch.expected_gross_utility <= ch.full_info_utility + 1e-9
    assert math.isclose(
        ch.net_attentional_welfare,
        ch.expected_gross_utility - ch.attention_cost,
        abs_tol=1e-9,
    )
    assert math.isclose(
        ch.mutual_information_bits,
        ch.mutual_information_nats / math.log(2.0),
        abs_tol=1e-9,
    )


def test_dominated_action_gets_zero_mass() -> None:
    ch = kamenica.InattentionCompiler(
        [0.5, 0.5],
        [[10.0, 0.0], [0.0, 10.0], [-1.0, -1.0]],
        info_cost_per_nat=0.5,
    ).compile()
    assert all(p <= 1e-9 for p in ch.transition[2])
    assert 2 not in ch.active_actions


def test_kappa_limits() -> None:
    payoffs = [[10.0, 0.0], [0.0, 10.0]]
    cheap = kamenica.InattentionCompiler(
        [0.4, 0.6], payoffs, info_cost_per_nat=0.01
    ).compile()
    assert abs(cheap.expected_gross_utility - cheap.full_info_utility) <= 0.05
    dear = kamenica.InattentionCompiler(
        [0.4, 0.6], payoffs, info_cost_per_nat=1000.0
    ).compile()
    assert dear.mutual_information_nats <= 0.01
    assert abs(dear.expected_gross_utility - dear.no_info_utility) <= 0.05


def test_compiler_validation_errors() -> None:
    with pytest.raises(ValueError):
        kamenica.InattentionCompiler([], [[1.0]], info_cost_per_nat=1.0)
    with pytest.raises(ValueError):
        kamenica.InattentionCompiler([1.0], [[1.0, 2.0]], info_cost_per_nat=1.0)
    with pytest.raises(ValueError):
        kamenica.InattentionCompiler([1.0], [[float("nan")]], info_cost_per_nat=1.0)
    with pytest.raises(ValueError):
        kamenica.InattentionCompiler([1.0], [[1.0]], info_cost_per_nat=0.0)
    with pytest.raises(ValueError):
        kamenica.InattentionCompiler([1.0], [[1.0]], info_cost_per_nat=-2.0)


def test_audit_extremes() -> None:
    rp = [[0.0, 0.0], [0.0, 10.0]]
    sp = [[1.0, 1.0], [1.0, 1.0]]
    perfect = kamenica.audit_disclosure(
        counts=[[500, 0], [0, 500]], receiver_payoffs=rp, sender_payoffs=sp
    )
    assert math.isclose(perfect.mutual_information_nats, math.log(2.0), abs_tol=1e-9)
    assert math.isclose(perfect.informativeness_ratio, 1.0, abs_tol=1e-9)
    pooled = kamenica.audit_disclosure(
        counts=[[500, 500]], receiver_payoffs=rp, sender_payoffs=sp
    )
    assert pooled.mutual_information_nats == 0.0
    with pytest.raises(ValueError):
        kamenica.audit_disclosure(counts=[], receiver_payoffs=rp, sender_payoffs=sp)
    with pytest.raises(ValueError):
        kamenica.audit_disclosure(
            counts=[[500, 0], [0, 500]],
            receiver_payoffs=rp,
            sender_payoffs=sp,
            reference_prior=[0.5, 0.6],
        )


def test_snapshot_bytes_roundtrip() -> None:
    comp = kamenica.InattentionCompiler(
        [0.3, 0.7], [[1.0, 2.0], [3.0, 0.5]], info_cost_per_nat=1.25
    )
    restored = kamenica.InattentionCompiler.from_bytes(comp.to_bytes())
    assert restored.to_bytes() == comp.to_bytes()
    assert math.isclose(
        restored.compile().net_attentional_welfare,
        comp.compile().net_attentional_welfare,
        abs_tol=1e-12,
    )
    with pytest.raises(ValueError):
        kamenica.InattentionCompiler.from_bytes(b"garbage")


def test_duality_gap_certificate() -> None:
    prior = [0.3, 0.45, 0.25]
    payoffs = [
        [10.0, 0.0, 2.0],
        [0.0, 9.0, 3.0],
        [1.0, 2.0, 11.0],
        [4.0, 4.0, 4.0],
    ]
    ch = kamenica.InattentionCompiler(prior, payoffs, 0.8).compile()
    assert ch.duality_gap >= 0.0
    assert ch.duality_gap <= 1e-6
    # The variational bound recomputed from the channel's own
    # marginals must equal net welfare plus the gap.
    kappa = 0.8
    ub = 0.0
    for s in range(3):
        m = max(payoffs[a][s] for a in range(4) if ch.action_marginals[a] > 0.0)
        z = sum(
            ch.action_marginals[a] * math.exp((payoffs[a][s] - m) / kappa)
            for a in range(4)
            if ch.action_marginals[a] > 0.0
        )
        ub += prior[s] * (m + kappa * math.log(z))
    assert math.isclose(
        ub - ch.net_attentional_welfare, ch.duality_gap, abs_tol=1e-6
    )


def test_frontier_monotonicity_and_endpoints() -> None:
    prior = [0.3, 0.45, 0.25]
    payoffs = [
        [10.0, 0.0, 2.0],
        [0.0, 9.0, 3.0],
        [1.0, 2.0, 11.0],
        [4.0, 4.0, 4.0],
    ]
    kappas = [0.01, 0.2, 0.8, 3.0, 12.0, 48.0]
    pts = kamenica.frontier(prior, payoffs, kappas)
    assert [p.kappa for p in pts] == kappas
    for prev, cur in zip(pts, pts[1:]):
        assert cur.mutual_information_nats <= prev.mutual_information_nats + 1e-9
        assert cur.net_attentional_welfare <= prev.net_attentional_welfare + 1e-9
        assert cur.duality_gap >= 0.0
    probe = kamenica.InattentionCompiler(prior, payoffs, 1.0).compile()
    assert pts[-1].mutual_information_nats <= 1e-6
    assert math.isclose(
        pts[-1].net_attentional_welfare, probe.no_info_utility, abs_tol=1e-6
    )
    assert math.isclose(
        pts[0].net_attentional_welfare, probe.full_info_utility, abs_tol=0.02
    )


def test_frontier_validation() -> None:
    prior = [0.5, 0.5]
    payoffs = [[3.0, 0.0], [0.0, 2.0]]
    with pytest.raises(ValueError):
        kamenica.frontier(prior, payoffs, [])
    with pytest.raises(ValueError):
        kamenica.frontier(prior, payoffs, [1.0, -2.0])
    with pytest.raises(ValueError):
        kamenica.frontier(prior, payoffs, [float("nan")])

def test_version() -> None:
    import kamenica
    assert isinstance(kamenica.__version__, str)
    assert kamenica.__version__ == "0.4.1"
