"""Rational inattention Blahut-Arimoto compression and Bayesian persuasion selective-disclosure auditing."""

from ._kamenica import (
    BinaryPersuasionEquilibrium,
    DisclosureAuditReport,
    FrontierPoint,
    InattentionCompiler,
    OptimalChannel,
    audit_disclosure,
    compile_batch,
    frontier,
    solve_binary_persuasion,
)

__version__ = "0.4.1"

__all__ = [
    "BinaryPersuasionEquilibrium",
    "DisclosureAuditReport",
    "FrontierPoint",
    "InattentionCompiler",
    "OptimalChannel",
    "audit_disclosure",
    "compile_batch",
    "frontier",
    "solve_binary_persuasion",
]
