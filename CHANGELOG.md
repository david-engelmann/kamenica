# Changelog

All notable changes to `kamenica` are documented in this file.

## [Unreleased]

### Added
- Phase 1 correctness hardening (brief §5, gates G1–G4): binary
  persuasion solver vs the Kamenica–Gentzkow concave-envelope closed
  form on 1,000 random instances (Bayes plausibility and threshold
  posterior verified), Blahut–Arimoto compiler vs a brute-force grid
  search over the 2x2 channel simplex, objective non-decreasing in the
  iteration cap, probability-consistency identities on 200 random
  games, and a 10,000-mutation `from_bytes` fuzz that must never
  panic. Test counts: **12 Rust** (2 unit + 10 integration in
  `crates/kamenica/tests/phase1_oracles.rs`), **11 Python**.

## [0.2.0] - 2026-11-28

### Added
- Precomputed state-shifted Boltzmann kernel (`W[s * n_actions + a]`) inside `InattentionCompiler::compile` eliminating inner-loop transcendental calls, plus GIL-free `compile_batch`.

## [0.1.0] - 2026-11-27

### Added
- Sims (2003) / Matějka & McKay (2015) Rational Inattention discrete-choice channel compiler (`InattentionCompiler`, `OptimalChannel`) solved via log-sum-exp stabilized Blahut–Arimoto alternating minimization with `pickle` binary snapshots.
- Exact Kamenica & Gentzkow (2011) binary Bayesian persuasion concavification solver (`solve_binary_persuasion -> BinaryPersuasionEquilibrium`).
- Empirical subagent selective-disclosure and sycophantic-framing auditor (`audit_disclosure -> DisclosureAuditReport`).
