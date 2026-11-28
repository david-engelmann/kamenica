# Changelog

All notable changes to `kamenica` are documented in this file.

## [0.1.0] - 2026-11-27

### Added
- Sims (2003) / Matějka & McKay (2015) Rational Inattention discrete-choice channel compiler (`InattentionCompiler`, `OptimalChannel`) solved via log-sum-exp stabilized Blahut–Arimoto alternating minimization with `pickle` binary snapshots.
- Exact Kamenica & Gentzkow (2011) binary Bayesian persuasion concavification solver (`solve_binary_persuasion -> BinaryPersuasionEquilibrium`).
- Empirical subagent selective-disclosure and sycophantic-framing auditor (`audit_disclosure -> DisclosureAuditReport`).
