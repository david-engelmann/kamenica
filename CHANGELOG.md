# Changelog

All notable changes to `kamenica` are documented in this file.

## [0.2.0] - 2026-11-28

### Added
- Precomputed state-shifted Boltzmann kernel (`W[s * n_actions + a]`) inside `InattentionCompiler::compile` eliminating inner-loop transcendental calls, plus GIL-free `compile_batch`.

## [0.1.0] - 2026-11-27

### Added
- Sims (2003) / Matějka & McKay (2015) Rational Inattention discrete-choice channel compiler (`InattentionCompiler`, `OptimalChannel`) solved via log-sum-exp stabilized Blahut–Arimoto alternating minimization with `pickle` binary snapshots.
- Exact Kamenica & Gentzkow (2011) binary Bayesian persuasion concavification solver (`solve_binary_persuasion -> BinaryPersuasionEquilibrium`).
- Empirical subagent selective-disclosure and sycophantic-framing auditor (`audit_disclosure -> DisclosureAuditReport`).
