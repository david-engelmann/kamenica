# Changelog

All notable changes to `kamenica` are documented in this file.

## Unreleased

- Suite hygiene: added `deny.toml`, set crate `homepage` to `https://david-engelmann.github.io/scalepan/`, linked `cambist v1.0.0` + live WASM playground and the `scalepan` empirical report site, and decoupled `macos` from blocking GitHub Release creation in `release.yml`.

## [0.4.3] - 2026-12-10

### Changed
- Updated `README.md` (`Did It Actually Work`) and `assets/money-shot.svg` with strong-baseline `scalepan` v0.5 margins, multi-seed spreads, and honest verdicts.
- Removed the redundant `package.homepage` key from `crates/kamenica/Cargo.toml` to eliminate the Cargo manifest warning.

## [Unreleased]

### Fixed
- Bounded `InattentionCompiler::from_bytes` prior and payoff matrix pre-allocations by remaining wire bytes with a corrupt-header regression test.

### Changed
- Launch-readiness packaging & polish: `crates/kamenica/LICENSE` for clean `.crate` archives, Python package `__version__`, live CI badge in `README.md`, automated GitHub Release artifact upload in `release.yml`, `wasm32`-safe `usize::try_from` length decoding in `from_bytes`.
- Upgraded `kamenica-py` Python bindings from `pyo3 0.24` to `pyo3 0.30.1` (`abi3-py39`), added `docs/` API reference and index, and refreshed `assets/demo.svg` via `docs/demo/capture.py`.


## [0.4.2] - 2026-12-09

### Documentation
- Added one-line `pip install kamenica` and `cargo add kamenica` install commands to the top of the `README.md` quickstart, `docs/README.md`, and `docs.rs` crate docs.

## [0.4.1] - 2026-12-08

### Fixed
- Switched relative `README.md` asset and documentation links to canonical GitHub URLs so images and links render on `crates.io` and PyPI.

### Changed
- Added `homepage` metadata to `crates/kamenica/Cargo.toml` and updated `Cargo.lock` (`serde` / `serde_core` `1.0.230`).

## [0.4.0] - 2026-11-30

### Added
- Phase 2 upgrade (brief §5): `InattentionCompiler::frontier`
  rate-utility sweep API (Python `kamenica.frontier` returning
  `FrontierPoint` summaries) and a `duality_gap` certificate field
  on `OptimalChannel` - the variational upper bound
  `kappa * E_s[log sum_a q(a) exp(U(a, s) / kappa)]` at the
  channel's own marginals minus its net welfare, nonnegative for
  every feasible channel and zero at the Blahut-Arimoto fixed
  point. Oracles in `crates/kamenica/tests/phase2_frontier.rs`:
  the bound is recomputed independently and shown to dominate
  2,000 random feasible channels across 200 random problems,
  converged gaps are at most 1e-6, and the frontier is monotone
  with the correct full-information and no-information endpoint
  limits. Benchmark refreshed: the 300-channel suite now also
  reports the mean duality gap (5.4e-16) and a seven-point
  frontier sweep. Test counts: **15 Rust** (2 unit + 13
  integration), **14 Python**.
- Phase 1 correctness hardening (brief §5, gates G1-G4): binary
  persuasion solver vs the Kamenica-Gentzkow concave-envelope closed
  form on 1,000 random instances (Bayes plausibility and threshold
  posterior verified), Blahut-Arimoto compiler vs a brute-force grid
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
- Sims (2003) / Matějka & McKay (2015) Rational Inattention discrete-choice channel compiler (`InattentionCompiler`, `OptimalChannel`) solved via log-sum-exp stabilized Blahut-Arimoto alternating minimization with `pickle` binary snapshots.
- Exact Kamenica & Gentzkow (2011) binary Bayesian persuasion concavification solver (`solve_binary_persuasion -> BinaryPersuasionEquilibrium`).
- Empirical subagent selective-disclosure and sycophantic-framing auditor (`audit_disclosure -> DisclosureAuditReport`).
