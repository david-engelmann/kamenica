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
