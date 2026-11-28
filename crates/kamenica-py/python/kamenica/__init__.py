"""Rational inattention Blahut-Arimoto compression and Bayesian persuasion selective-disclosure auditing."""

from ._kamenica import (
    BinaryPersuasionEquilibrium,
    DisclosureAuditReport,
    InattentionCompiler,
    OptimalChannel,
    audit_disclosure,
    solve_binary_persuasion,
)

__all__ = [
    "BinaryPersuasionEquilibrium",
    "DisclosureAuditReport",
    "InattentionCompiler",
    "OptimalChannel",
    "audit_disclosure",
    "solve_binary_persuasion",
]
