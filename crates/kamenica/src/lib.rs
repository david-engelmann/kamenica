#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Rational inattention discrete-choice channel compression (Sims 2003; Matějka & McKay 2015;
//! Blahut-Arimoto alternating minimization) and Kamenica & Gentzkow (2011) Bayesian persuasion
//! selective-disclosure auditing for multi-agent communication.
//!
//! # Install
//!
//! ```sh
//! cargo add kamenica
//! ```
//!
//! Python bindings are available via `pip install kamenica` (`import kamenica`).
//!
//! # Quickstart
//!
//! ```rust
//! use kamenica::{InattentionCompiler, audit_disclosure, solve_binary_persuasion};
//!
//! let prior = vec![0.70, 0.20, 0.10];
//! let payoffs = vec![
//!     vec![10.0, -5.0, -40.0], // promote
//!     vec![2.0,   6.0,  -4.0], // canary_hold
//!     vec![0.0,   0.0,   5.0], // rollback
//! ];
//! let compiler = InattentionCompiler::new(prior, payoffs, 3.0, 500, 1e-12).unwrap();
//! let ch = compiler.compile().unwrap();
//! assert!(ch.mutual_information_nats > 0.0);
//!
//! let kg = solve_binary_persuasion(0.30, 0.75).unwrap();
//! assert!((kg.persuaded_approval_rate - 0.40).abs() < 1e-12);
//!
//! let audit = audit_disclosure(
//!     &[vec![60, 0], vec![10, 30]],
//!     &[vec![10.0, -30.0], vec![0.0, 0.0]],
//!     &[vec![0.0, 0.0], vec![1.0, 1.0]],
//!     None,
//! ).unwrap();
//! assert!(audit.informativeness_ratio > 0.0);
//! ```

use serde::{Deserialize, Serialize};
use thiserror::Error;

const SNAP_KAMENICA: &[u8; 4] = b"KM01";
const PROB_TOL: f64 = 1e-6;
const ACTIVE_MASS_THRESH: f64 = 1e-4;
const LN_2: f64 = std::f64::consts::LN_2;

/// Typed errors returned by `kamenica` channel compilers and persuasion auditors.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum KamenicaError {
    /// The prior is empty, has a non-finite or non-positive entry, or does not sum to 1.
    #[error("prior must be non-empty, finite, strictly positive, and sum to 1.0")]
    InvalidPrior,
    /// The payoff matrix is empty, ragged, mismatched with the prior, or has a non-finite entry.
    #[error(
        "payoff matrix must be non-empty with shape [num_actions][num_states] and finite entries"
    )]
    InvalidPayoffMatrix,
    /// The information cost per nat is not finite and strictly positive.
    #[error("info_cost_per_nat must be finite and > 0 (got {0})")]
    InvalidInfoCost(f64),
    /// A frontier sweep was called with no attention prices.
    #[error("frontier sweep requires at least one kappa")]
    EmptyKappaSweep,
    /// The iteration cap is zero or the tolerance is not finite and strictly inside (0, 1).
    #[error("invalid convergence parameters: max_iter={max_iter}, tol={tol}")]
    InvalidSolverParams {
        /// The rejected iteration cap.
        max_iter: usize,
        /// The rejected convergence tolerance.
        tol: f64,
    },
    /// The binary persuasion prior or receiver threshold lies outside the open interval (0, 1).
    #[error("invalid binary persuasion parameters: prior={prior}, threshold={threshold} (require (0, 1))")]
    InvalidBinaryPersuasion {
        /// The prior probability of the favorable state, as passed.
        prior: f64,
        /// The receiver's approval threshold, as passed.
        threshold: f64,
    },
    /// The contingency table is empty, ragged, or has a zero total count.
    #[error(
        "contingency table must be non-empty [num_signals][num_states] with positive total count"
    )]
    InvalidContingencyCounts,
    /// The reference prior has the wrong length, a negative or non-finite entry, or does not sum to 1.
    #[error("reference prior length mismatch or invalid probabilities")]
    InvalidReferencePrior,
    /// A binary snapshot could not be decoded, with the reason given.
    #[error("corrupted binary state snapshot: {0}")]
    CorruptedSnapshot(&'static str),
}

#[derive(Debug, Clone, Copy, Default)]
struct NeumaierSum {
    sum: f64,
    comp: f64,
}

impl NeumaierSum {
    #[inline]
    fn add(&mut self, value: f64) {
        let t = self.sum + value;
        if self.sum.abs() >= value.abs() {
            self.comp += (self.sum - t) + value;
        } else {
            self.comp += (value - t) + self.sum;
        }
        self.sum = t;
    }

    #[inline]
    fn total(self) -> f64 {
        self.sum + self.comp
    }
}

/// Optimal rational-inattention communication channel solved via Matějka-McKay / Blahut-Arimoto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptimalChannel {
    /// Conditional signal/recommendation probabilities `transition[action][state] = P*(a | theta)`.
    pub transition: Vec<Vec<f64>>,
    /// Unconditional action/signal probabilities `action_marginals[action] = P*(a)`.
    pub action_marginals: Vec<f64>,
    /// Posterior beliefs `posteriors[action][state] = P*(theta | a)`.
    pub posteriors: Vec<Vec<f64>>,
    /// Action indices receiving non-negligible probability mass (`P*(a) >= 1e-4`).
    pub active_actions: Vec<usize>,
    /// Mutual information between state and signal, in nats.
    pub mutual_information_nats: f64,
    /// Mutual information between state and signal, in bits.
    pub mutual_information_bits: f64,
    /// Entropy of the prior over states, in nats. Upper bound on the mutual information.
    pub state_entropy_nats: f64,
    /// Expected payoff of the recommended actions before the attention cost.
    pub expected_gross_utility: f64,
    /// Attention cost, equal to `info_cost_per_nat * mutual_information_nats`.
    pub attention_cost: f64,
    /// Expected gross utility minus the attention cost.
    pub net_attentional_welfare: f64,
    /// Duality-gap certificate: the variational upper bound
    /// `kappa * E_s[log sum_a q(a) exp(U(a, s) / kappa)]`, evaluated
    /// at this channel's own action marginals `q`, minus
    /// `net_attentional_welfare`. The bound holds for every strictly
    /// positive marginal `q` and every feasible channel, so the gap
    /// is nonnegative for any compiled channel and vanishes exactly
    /// at the Blahut-Arimoto fixed point; it certifies how far the
    /// returned channel can be from optimal.
    #[serde(default)]
    pub duality_gap: f64,
    /// Expected payoff if the receiver saw the exact state, with no attention cost.
    pub full_info_utility: f64,
    /// Expected payoff of the best single action chosen on the prior alone.
    pub no_info_utility: f64,
    /// Number of Blahut-Arimoto iterations run.
    pub iterations: usize,
    /// Whether the iteration met the tolerance before reaching the iteration cap.
    pub converged: bool,
}

/// Sims (2003) / Matějka-McKay (2015) Rational Inattention Channel Compiler.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InattentionCompiler {
    prior: Vec<f64>,
    payoffs: Vec<Vec<f64>>,
    info_cost_per_nat: f64,
    max_iter: usize,
    tol: f64,
}

impl InattentionCompiler {
    /// Construct and validate an [`InattentionCompiler`].
    pub fn new(
        prior: Vec<f64>,
        payoffs: Vec<Vec<f64>>,
        info_cost_per_nat: f64,
        max_iter: usize,
        tol: f64,
    ) -> Result<Self, KamenicaError> {
        if prior.is_empty() {
            return Err(KamenicaError::InvalidPrior);
        }
        let mut p_sum = NeumaierSum::default();
        for &p in &prior {
            if !p.is_finite() || p <= 0.0 {
                return Err(KamenicaError::InvalidPrior);
            }
            p_sum.add(p);
        }
        let tot = p_sum.total();
        if (tot - 1.0).abs() > PROB_TOL {
            return Err(KamenicaError::InvalidPrior);
        }
        let norm_prior: Vec<f64> = prior.into_iter().map(|p| p / tot).collect();

        let k_states = norm_prior.len();
        if payoffs.is_empty() {
            return Err(KamenicaError::InvalidPayoffMatrix);
        }
        for row in &payoffs {
            if row.len() != k_states || row.iter().any(|x| !x.is_finite()) {
                return Err(KamenicaError::InvalidPayoffMatrix);
            }
        }
        if !info_cost_per_nat.is_finite() || info_cost_per_nat <= 0.0 {
            return Err(KamenicaError::InvalidInfoCost(info_cost_per_nat));
        }
        if max_iter == 0 || !tol.is_finite() || tol <= 0.0 || tol >= 1.0 {
            return Err(KamenicaError::InvalidSolverParams { max_iter, tol });
        }

        Ok(Self {
            prior: norm_prior,
            payoffs,
            info_cost_per_nat,
            max_iter,
            tol,
        })
    }

    /// Solve the globally optimal compressed communication channel via log-sum-exp stabilized
    /// Blahut-Arimoto alternating minimization.
    #[allow(clippy::needless_range_loop)]
    pub fn compile(&self) -> Result<OptimalChannel, KamenicaError> {
        let n_actions = self.payoffs.len();
        let n_states = self.prior.len();
        let inv_kappa = 1.0 / self.info_cost_per_nat;

        // Initialize strictly positive uniform marginal prior over actions so every candidate
        // action lies in the interior of the simplex at t = 0.
        // Exact state-wise strict dominance pre-filter: if action `b` strictly beats `a` in every
        // state theta, then P*(a | theta) = 0 identically for all kappa > 0.
        let mut dominated = vec![false; n_actions];
        for a in 0..n_actions {
            for b in 0..n_actions {
                if a == b || dominated[b] {
                    continue;
                }
                if (0..n_states).all(|s| self.payoffs[b][s] > self.payoffs[a][s]) {
                    dominated[a] = true;
                    break;
                }
            }
        }
        let n_undom = dominated.iter().filter(|&&d| !d).count().max(1);
        let mut q_a = vec![0.0_f64; n_actions];
        for a in 0..n_actions {
            if !dominated[a] {
                q_a[a] = 1.0 / (n_undom as f64);
            }
        }

        // Precompute state-shifted Boltzmann kernel W[s * n_actions + a] = exp((U(a, s) - max_u[s]) / kappa)
        // ONCE outside the Blahut–Arimoto loop so every iteration is pure SIMD-friendly dot products!
        let mut max_u = vec![f64::NEG_INFINITY; n_states];
        let mut w_mat = vec![0.0_f64; n_states * n_actions];
        for s in 0..n_states {
            let mut mu = f64::NEG_INFINITY;
            for a in 0..n_actions {
                if !dominated[a] && self.payoffs[a][s] > mu {
                    mu = self.payoffs[a][s];
                }
            }
            max_u[s] = mu;
            let row = s * n_actions;
            for a in 0..n_actions {
                if !dominated[a] {
                    w_mat[row + a] = ((self.payoffs[a][s] - mu) * inv_kappa).exp();
                }
            }
        }

        let eval_dual_obj = |q_cand: &[f64]| -> f64 {
            let mut acc = 0.0_f64;
            for s in 0..n_states {
                let row = &w_mat[s * n_actions..(s + 1) * n_actions];
                let mut z_s = 0.0_f64;
                for a in 0..n_actions {
                    z_s += q_cand[a] * row[a];
                }
                acc += self.prior[s] * (max_u[s] + self.info_cost_per_nat * z_s.max(1e-300).ln());
            }
            acc
        };

        let mut converged = false;
        let mut iterations = 0usize;
        let mut weighted_inv_z = vec![0.0_f64; n_states];
        let mut next_q = vec![0.0_f64; n_actions];
        let mut extrap_q = vec![0.0_f64; n_actions];

        for it in 1..=self.max_iter {
            iterations = it;
            for s in 0..n_states {
                let row = &w_mat[s * n_actions..(s + 1) * n_actions];
                let mut z_s = 0.0_f64;
                for a in 0..n_actions {
                    z_s += q_a[a] * row[a];
                }
                weighted_inv_z[s] = if z_s > 0.0 { self.prior[s] / z_s } else { 0.0 };
            }

            let mut max_r = 1.0_f64;
            let mut l1_diff = 0.0_f64;
            for a in 0..n_actions {
                if dominated[a] {
                    next_q[a] = 0.0;
                    continue;
                }
                let mut r_a = 0.0_f64;
                for s in 0..n_states {
                    r_a += weighted_inv_z[s] * w_mat[s * n_actions + a];
                }
                if r_a > max_r {
                    max_r = r_a;
                }
                let nq = (q_a[a] * r_a).max(0.0);
                l1_diff += (nq - q_a[a]).abs();
                next_q[a] = nq;
            }
            let duality_gap = self.info_cost_per_nat * max_r.ln().max(0.0);

            if l1_diff <= self.tol || duality_gap <= self.tol {
                q_a.copy_from_slice(&next_q);
                converged = true;
                break;
            }

            // Monotone geometric extrapolation step every 2nd iteration
            if (it & 1) == 0 {
                let base_obj = eval_dual_obj(&next_q);
                let best_obj = base_obj;
                let mut accepted = false;
                for &power in &[12.0_f64, 3.0_f64] {
                    let mut extrap_sum = 0.0_f64;
                    for a in 0..n_actions {
                        if next_q[a] > 1e-300 && q_a[a] > 1e-300 {
                            let ratio = (next_q[a] / q_a[a]).clamp(1e-2, 1e2);
                            let val = next_q[a] * ratio.powf(power);
                            extrap_q[a] = val;
                            extrap_sum += val;
                        } else {
                            extrap_q[a] = 0.0;
                        }
                    }
                    if extrap_sum > 0.0 && extrap_sum.is_finite() {
                        let inv_es = 1.0 / extrap_sum;
                        for val in &mut extrap_q {
                            *val *= inv_es;
                        }
                        let cand_obj = eval_dual_obj(&extrap_q);
                        if cand_obj > best_obj {
                            q_a.copy_from_slice(&extrap_q);
                            accepted = true;
                            break;
                        }
                    }
                }
                if !accepted {
                    q_a.copy_from_slice(&next_q);
                }
            } else {
                q_a.copy_from_slice(&next_q);
            }
        }

        let mut cond = vec![vec![0.0_f64; n_states]; n_actions];
        for s in 0..n_states {
            let row = &w_mat[s * n_actions..(s + 1) * n_actions];
            let mut z_s = 0.0_f64;
            for a in 0..n_actions {
                z_s += q_a[a] * row[a];
            }
            if z_s > 0.0 {
                let inv_zs = 1.0 / z_s;
                for a in 0..n_actions {
                    cond[a][s] = (q_a[a] * row[a] * inv_zs).clamp(0.0, 1.0);
                }
            }
        }

        // Compute posteriors, mutual information I(Theta; A), state entropy H(Theta), and welfare benchmarks
        let mut posteriors = vec![vec![0.0_f64; n_states]; n_actions];
        let mut active_actions = Vec::new();
        for a in 0..n_actions {
            if q_a[a] >= ACTIVE_MASS_THRESH {
                active_actions.push(a);
            }
            if q_a[a] > 1e-30 {
                for s in 0..n_states {
                    posteriors[a][s] = (self.prior[s] * cond[a][s] / q_a[a]).clamp(0.0, 1.0);
                }
            } else {
                posteriors[a].clone_from(&self.prior);
            }
        }

        let mut mi = NeumaierSum::default();
        let mut gross = NeumaierSum::default();
        let mut h_state = NeumaierSum::default();
        let mut full_info = NeumaierSum::default();

        for s in 0..n_states {
            let ps = self.prior[s];
            h_state.add(-ps * ps.ln());
            let mut best_u = f64::NEG_INFINITY;
            for a in 0..n_actions {
                if self.payoffs[a][s] > best_u {
                    best_u = self.payoffs[a][s];
                }
                let p_as = cond[a][s];
                gross.add(ps * p_as * self.payoffs[a][s]);
                if p_as > 1e-30 && q_a[a] > 1e-30 {
                    mi.add(ps * p_as * (p_as / q_a[a]).ln());
                }
            }
            full_info.add(ps * best_u);
        }

        let mut no_info_best = f64::NEG_INFINITY;
        for a in 0..n_actions {
            let mut eu = NeumaierSum::default();
            for s in 0..n_states {
                eu.add(self.prior[s] * self.payoffs[a][s]);
            }
            if eu.total() > no_info_best {
                no_info_best = eu.total();
            }
        }

        let mi_nats = mi.total().max(0.0);
        let gross_val = gross.total();
        let att_cost = self.info_cost_per_nat * mi_nats;
        let net_welfare = gross_val - att_cost;

        // Variational (Gibbs) upper bound on the optimal net welfare,
        // evaluated at the channel's own action marginals: for every
        // strictly positive q, kappa * E_s[log sum_a q(a) exp(U/kappa)]
        // bounds the net welfare of every feasible channel. The
        // difference to this channel's net welfare is the duality gap.
        let mut ub = NeumaierSum::default();
        for s in 0..n_states {
            let mut m = f64::NEG_INFINITY;
            for a in 0..n_actions {
                if q_a[a] > 0.0 && self.payoffs[a][s] > m {
                    m = self.payoffs[a][s];
                }
            }
            let mut z = NeumaierSum::default();
            for a in 0..n_actions {
                if q_a[a] > 0.0 {
                    z.add(q_a[a] * ((self.payoffs[a][s] - m) * inv_kappa).exp());
                }
            }
            ub.add(self.prior[s] * (m + self.info_cost_per_nat * z.total().ln()));
        }
        let duality_gap = (ub.total() - net_welfare).max(0.0);

        Ok(OptimalChannel {
            transition: cond,
            action_marginals: q_a,
            posteriors,
            active_actions,
            mutual_information_nats: mi_nats,
            mutual_information_bits: mi_nats / LN_2,
            state_entropy_nats: h_state.total().max(0.0),
            expected_gross_utility: gross_val,
            attention_cost: att_cost,
            net_attentional_welfare: net_welfare,
            duality_gap,
            full_info_utility: full_info.total(),
            no_info_utility: no_info_best,
            iterations,
            converged,
        })
    }

    /// Serialize the compiler configuration (prior, payoffs, cost, and solver settings) to a little-endian binary snapshot with a magic header.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(SNAP_KAMENICA);
        write_f64(&mut buf, self.info_cost_per_nat);
        write_u64(&mut buf, self.max_iter as u64);
        write_f64(&mut buf, self.tol);
        write_u64(&mut buf, self.prior.len() as u64);
        for &p in &self.prior {
            write_f64(&mut buf, p);
        }
        write_u64(&mut buf, self.payoffs.len() as u64);
        for row in &self.payoffs {
            for &u in row {
                write_f64(&mut buf, u);
            }
        }
        buf
    }

    /// Decode a snapshot written by [`InattentionCompiler::to_bytes`] and re-validate it.
    ///
    /// # Errors
    ///
    /// Returns [`KamenicaError::CorruptedSnapshot`] for a bad header or truncated input, and the
    /// usual validation errors if the decoded configuration is invalid.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, KamenicaError> {
        let mut cur = 0usize;
        if bytes.len() < 4 || &bytes[0..4] != SNAP_KAMENICA {
            return Err(KamenicaError::CorruptedSnapshot("invalid magic header"));
        }
        cur += 4;
        let kappa = read_f64(bytes, &mut cur)?;
        let max_iter = usize::try_from(read_u64(bytes, &mut cur)?)
            .map_err(|_| KamenicaError::CorruptedSnapshot("max_iter overflow"))?;
        let tol = read_f64(bytes, &mut cur)?;
        let k_states = usize::try_from(read_u64(bytes, &mut cur)?)
            .map_err(|_| KamenicaError::CorruptedSnapshot("state count overflow"))?;
        if k_states == 0 || k_states > 10_000 {
            return Err(KamenicaError::CorruptedSnapshot("invalid state count"));
        }
        if k_states.saturating_mul(8) > bytes.len().saturating_sub(cur) {
            return Err(KamenicaError::CorruptedSnapshot(
                "prior exceeds remaining bytes",
            ));
        }
        let mut prior = Vec::with_capacity(k_states);
        for _ in 0..k_states {
            prior.push(read_f64(bytes, &mut cur)?);
        }
        let n_actions = usize::try_from(read_u64(bytes, &mut cur)?)
            .map_err(|_| KamenicaError::CorruptedSnapshot("action count overflow"))?;
        if n_actions == 0 || n_actions > 10_000 {
            return Err(KamenicaError::CorruptedSnapshot("invalid action count"));
        }
        if n_actions.saturating_mul(k_states).saturating_mul(8) > bytes.len().saturating_sub(cur) {
            return Err(KamenicaError::CorruptedSnapshot(
                "payoff matrix exceeds remaining bytes",
            ));
        }
        let mut payoffs = Vec::with_capacity(n_actions);
        for _ in 0..n_actions {
            let mut row = Vec::with_capacity(k_states);
            for _ in 0..k_states {
                row.push(read_f64(bytes, &mut cur)?);
            }
            payoffs.push(row);
        }
        if cur != bytes.len() {
            return Err(KamenicaError::CorruptedSnapshot("trailing bytes"));
        }
        Self::new(prior, payoffs, kappa, max_iter, tol)
    }
}

/// One point on the rate-utility frontier: the optimal channel's
/// summary statistics at a single attention price `kappa`, as
/// returned by [`InattentionCompiler::frontier`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrontierPoint {
    /// Attention price (info cost per nat) for this point.
    pub kappa: f64,
    /// Mutual information of the optimal channel at this price, in nats.
    pub mutual_information_nats: f64,
    /// Mutual information of the optimal channel at this price, in bits.
    pub mutual_information_bits: f64,
    /// Expected payoff before the attention cost.
    pub expected_gross_utility: f64,
    /// Expected payoff minus the attention cost.
    pub net_attentional_welfare: f64,
    /// Duality-gap certificate of the underlying channel; see
    /// [`OptimalChannel::duality_gap`].
    pub duality_gap: f64,
    /// Number of actions receiving non-negligible probability mass.
    pub active_actions: usize,
    /// Whether the underlying compile met the tolerance.
    pub converged: bool,
}

impl InattentionCompiler {
    /// Sweep the rate-utility frontier over `kappas`, compiling the
    /// optimal channel at each attention price and returning its
    /// summary statistics in the order the prices were given.
    ///
    /// At exact optima, mutual information and net attentional
    /// welfare are both non-increasing as `kappa` grows: a higher
    /// attention price buys a coarser channel and weakly less net
    /// welfare, with the frontier running from the full-information
    /// value at `kappa -> 0` to the no-information value at
    /// `kappa -> infinity`.
    pub fn frontier(
        prior: Vec<f64>,
        payoffs: Vec<Vec<f64>>,
        kappas: &[f64],
        max_iter: usize,
        tol: f64,
    ) -> Result<Vec<FrontierPoint>, KamenicaError> {
        if kappas.is_empty() {
            return Err(KamenicaError::EmptyKappaSweep);
        }
        let mut out = Vec::with_capacity(kappas.len());
        for &kappa in kappas {
            let compiler = Self::new(prior.clone(), payoffs.clone(), kappa, max_iter, tol)?;
            let ch = compiler.compile()?;
            out.push(FrontierPoint {
                kappa,
                mutual_information_nats: ch.mutual_information_nats,
                mutual_information_bits: ch.mutual_information_bits,
                expected_gross_utility: ch.expected_gross_utility,
                net_attentional_welfare: ch.net_attentional_welfare,
                duality_gap: ch.duality_gap,
                active_actions: ch.active_actions.len(),
                converged: ch.converged,
            });
        }
        Ok(out)
    }
}

/// Exact Kamenica & Gentzkow (2011) concavification equilibrium for binary persuasion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BinaryPersuasionEquilibrium {
    /// Prior probability of the good state, as passed in.
    pub prior: f64,
    /// Posterior the receiver needs before approving, as passed in.
    pub receiver_threshold: f64,
    /// Conditional probability `P(recommend_approve | state = 1 [good])`.
    pub prob_recommend_given_good: f64,
    /// Conditional probability `P(recommend_approve | state = 0 [bad])` (strategic pooling rate!).
    pub prob_recommend_given_bad: f64,
    /// Approval rate achieved under optimal Bayes-plausible persuasion `min(1, prior / threshold)`.
    pub persuaded_approval_rate: f64,
    /// Approval rate under full honest disclosure (`prior`).
    pub honest_approval_rate: f64,
    /// Approval rate under uninformative pooling (`1.0` if `prior >= threshold`, else `0.0`).
    pub uninformative_approval_rate: f64,
    /// Rate at which bad states (`theta = 0`) are approved because of strategic coarsening.
    pub false_approval_inflation: f64,
}

/// Solve the exact Kamenica & Gentzkow (2011) binary persuasion concavification envelope where
/// receiver approves iff posterior $\mu \ge \tau$ and sender maximizes approval probability.
pub fn solve_binary_persuasion(
    prior: f64,
    receiver_threshold: f64,
) -> Result<BinaryPersuasionEquilibrium, KamenicaError> {
    if !prior.is_finite()
        || !receiver_threshold.is_finite()
        || !(0.0..1.0).contains(&prior)
        || !(0.0..1.0).contains(&receiver_threshold)
    {
        return Err(KamenicaError::InvalidBinaryPersuasion {
            prior,
            threshold: receiver_threshold,
        });
    }

    if prior >= receiver_threshold {
        Ok(BinaryPersuasionEquilibrium {
            prior,
            receiver_threshold,
            prob_recommend_given_good: 1.0,
            prob_recommend_given_bad: 1.0,
            persuaded_approval_rate: 1.0,
            honest_approval_rate: prior,
            uninformative_approval_rate: 1.0,
            false_approval_inflation: 1.0 - prior,
        })
    } else {
        let p_rec_bad = (prior * (1.0 - receiver_threshold)) / ((1.0 - prior) * receiver_threshold);
        let persuaded_rate = prior / receiver_threshold;
        let false_inflation = (1.0 - prior) * p_rec_bad;
        Ok(BinaryPersuasionEquilibrium {
            prior,
            receiver_threshold,
            prob_recommend_given_good: 1.0,
            prob_recommend_given_bad: p_rec_bad.clamp(0.0, 1.0),
            persuaded_approval_rate: persuaded_rate.clamp(0.0, 1.0),
            honest_approval_rate: prior,
            uninformative_approval_rate: 0.0,
            false_approval_inflation: false_inflation.max(0.0),
        })
    }
}

/// Empirical audit report quantifying Blackwell informativeness, Bayes-plausibility drift,
/// and strategic Kamenica-Gentzkow persuasion rent on a subagent summarizer channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisclosureAuditReport {
    /// Sum of all counts in the contingency table.
    pub total_observations: u64,
    /// Empirical state frequencies, `empirical_prior[state]`.
    pub empirical_prior: Vec<f64>,
    /// Empirical signal frequencies, `signal_marginals[signal]`.
    pub signal_marginals: Vec<f64>,
    /// Empirical posteriors `signal_posteriors[signal][state] = P(state | signal)`. A signal with no observations gets the empirical prior.
    pub signal_posteriors: Vec<Vec<f64>>,
    /// Empirical mutual information between signal and state, in nats.
    pub mutual_information_nats: f64,
    /// Entropy of the empirical prior, in nats.
    pub state_entropy_nats: f64,
    /// Mutual information divided by state entropy, clamped to [0, 1]. Equals 1 when the state entropy is zero.
    pub informativeness_ratio: f64,
    /// Total variation distance between the empirical prior and the reference prior, or 0 when no reference prior is given.
    pub prior_drift_tv: f64,
    /// Receiver expected payoff when it best-responds to each signal posterior.
    pub receiver_realized_utility: f64,
    /// Receiver expected payoff if it saw the exact state.
    pub receiver_full_info_utility: f64,
    /// Receiver expected payoff of the best single action on the empirical prior.
    pub receiver_no_info_utility: f64,
    /// Full-information payoff minus realized payoff, floored at 0.
    pub receiver_information_loss: f64,
    /// Sender expected payoff given the receiver actions induced by the signals.
    pub sender_channel_utility: f64,
    /// Sender expected payoff if the receiver saw the exact state.
    pub sender_full_info_utility: f64,
    /// `sender_channel_utility - sender_full_info_utility`: strictly `> 0` when selective coarsening
    /// inflates sender-preferred actions relative to full transparency!
    pub sender_persuasion_gain: f64,
}

/// Audit an empirical `(signal, realized_state)` contingency matrix `counts[signal][state]`
/// against `receiver_payoffs[action][state]` and `sender_payoffs[action][state]`.
#[allow(clippy::needless_range_loop)]
pub fn audit_disclosure(
    counts: &[Vec<u64>],
    receiver_payoffs: &[Vec<f64>],
    sender_payoffs: &[Vec<f64>],
    reference_prior: Option<&[f64]>,
) -> Result<DisclosureAuditReport, KamenicaError> {
    if counts.is_empty() || counts[0].is_empty() {
        return Err(KamenicaError::InvalidContingencyCounts);
    }
    let m_signals = counts.len();
    let k_states = counts[0].len();
    let mut total_obs = 0u64;
    let mut state_totals = vec![0u64; k_states];
    let mut sig_totals = vec![0u64; m_signals];

    for (m, row) in counts.iter().enumerate() {
        if row.len() != k_states {
            return Err(KamenicaError::InvalidContingencyCounts);
        }
        for (s, &c) in row.iter().enumerate() {
            total_obs = total_obs.saturating_add(c);
            state_totals[s] = state_totals[s].saturating_add(c);
            sig_totals[m] = sig_totals[m].saturating_add(c);
        }
    }
    if total_obs == 0 {
        return Err(KamenicaError::InvalidContingencyCounts);
    }

    let n_actions = receiver_payoffs.len();
    if n_actions == 0 || sender_payoffs.len() != n_actions {
        return Err(KamenicaError::InvalidPayoffMatrix);
    }
    for a in 0..n_actions {
        if receiver_payoffs[a].len() != k_states
            || sender_payoffs[a].len() != k_states
            || receiver_payoffs[a].iter().any(|x| !x.is_finite())
            || sender_payoffs[a].iter().any(|x| !x.is_finite())
        {
            return Err(KamenicaError::InvalidPayoffMatrix);
        }
    }

    let tot_f = total_obs as f64;
    let empirical_prior: Vec<f64> = state_totals.iter().map(|&c| (c as f64) / tot_f).collect();
    let signal_marginals: Vec<f64> = sig_totals.iter().map(|&c| (c as f64) / tot_f).collect();

    let prior_drift_tv = if let Some(ref_p) = reference_prior {
        if ref_p.len() != k_states {
            return Err(KamenicaError::InvalidReferencePrior);
        }
        let mut s_ref = 0.0_f64;
        for &p in ref_p {
            if !p.is_finite() || p < 0.0 {
                return Err(KamenicaError::InvalidReferencePrior);
            }
            s_ref += p;
        }
        if (s_ref - 1.0).abs() > PROB_TOL {
            return Err(KamenicaError::InvalidReferencePrior);
        }
        let mut l1 = 0.0_f64;
        for s in 0..k_states {
            l1 += (empirical_prior[s] - ref_p[s] / s_ref).abs();
        }
        0.5 * l1
    } else {
        0.0
    };

    let mut signal_posteriors = vec![vec![0.0_f64; k_states]; m_signals];
    let mut mi = NeumaierSum::default();
    let mut h_state = NeumaierSum::default();

    for s in 0..k_states {
        let ps = empirical_prior[s];
        if ps > 0.0 {
            h_state.add(-ps * ps.ln());
        }
    }

    let mut receiver_realized = NeumaierSum::default();
    let mut sender_channel = NeumaierSum::default();

    for m in 0..m_signals {
        let pm = signal_marginals[m];
        if sig_totals[m] == 0 {
            signal_posteriors[m].clone_from(&empirical_prior);
            continue;
        }
        let sm_f = sig_totals[m] as f64;
        for s in 0..k_states {
            let post = (counts[m][s] as f64) / sm_f;
            signal_posteriors[m][s] = post;
            let p_joint = (counts[m][s] as f64) / tot_f;
            if p_joint > 0.0 && empirical_prior[s] > 0.0 {
                mi.add(p_joint * (post / empirical_prior[s]).ln());
            }
        }

        // Receiver takes Bayes-optimal action a*(mu_m) maximizing sum_s mu_m[s] * U_R(a, s)
        let mut best_a = 0usize;
        let mut best_er = f64::NEG_INFINITY;
        for a in 0..n_actions {
            let mut er = 0.0_f64;
            for s in 0..k_states {
                er += signal_posteriors[m][s] * receiver_payoffs[a][s];
            }
            if er > best_er {
                best_er = er;
                best_a = a;
            }
        }
        receiver_realized.add(pm * best_er);

        let mut es = 0.0_f64;
        for s in 0..k_states {
            es += signal_posteriors[m][s] * sender_payoffs[best_a][s];
        }
        sender_channel.add(pm * es);
    }

    // Full-information benchmark: receiver observes exact state s and picks argmax_a U_R(a, s)
    let mut rec_full = NeumaierSum::default();
    let mut snd_full = NeumaierSum::default();
    for s in 0..k_states {
        let ps = empirical_prior[s];
        let mut best_a = 0usize;
        let mut best_u = f64::NEG_INFINITY;
        for a in 0..n_actions {
            if receiver_payoffs[a][s] > best_u {
                best_u = receiver_payoffs[a][s];
                best_a = a;
            }
        }
        rec_full.add(ps * best_u);
        snd_full.add(ps * sender_payoffs[best_a][s]);
    }

    // No-information benchmark: receiver picks single action on empirical_prior
    let mut rec_no_info = f64::NEG_INFINITY;
    for a in 0..n_actions {
        let mut eu = 0.0_f64;
        for s in 0..k_states {
            eu += empirical_prior[s] * receiver_payoffs[a][s];
        }
        if eu > rec_no_info {
            rec_no_info = eu;
        }
    }

    let mi_val = mi.total().max(0.0);
    let h_val = h_state.total().max(0.0);
    let info_ratio = if h_val > 0.0 {
        (mi_val / h_val).clamp(0.0, 1.0)
    } else {
        1.0
    };

    let r_real = receiver_realized.total();
    let r_full = rec_full.total();
    let s_chan = sender_channel.total();
    let s_full = snd_full.total();

    Ok(DisclosureAuditReport {
        total_observations: total_obs,
        empirical_prior,
        signal_marginals,
        signal_posteriors,
        mutual_information_nats: mi_val,
        state_entropy_nats: h_val,
        informativeness_ratio: info_ratio,
        prior_drift_tv,
        receiver_realized_utility: r_real,
        receiver_full_info_utility: r_full,
        receiver_no_info_utility: rec_no_info,
        receiver_information_loss: (r_full - r_real).max(0.0),
        sender_channel_utility: s_chan,
        sender_full_info_utility: s_full,
        sender_persuasion_gain: s_chan - s_full,
    })
}

#[inline]
fn write_u64(buf: &mut Vec<u8>, v: u64) {
    buf.extend_from_slice(&v.to_le_bytes());
}

#[inline]
fn write_f64(buf: &mut Vec<u8>, v: f64) {
    buf.extend_from_slice(&v.to_le_bytes());
}

#[inline]
fn read_u64(bytes: &[u8], cur: &mut usize) -> Result<u64, KamenicaError> {
    if *cur + 8 > bytes.len() {
        return Err(KamenicaError::CorruptedSnapshot(
            "unexpected EOF reading u64",
        ));
    }
    let mut arr = [0u8; 8];
    arr.copy_from_slice(&bytes[*cur..*cur + 8]);
    *cur += 8;
    Ok(u64::from_le_bytes(arr))
}

#[inline]
fn read_f64(bytes: &[u8], cur: &mut usize) -> Result<f64, KamenicaError> {
    if *cur + 8 > bytes.len() {
        return Err(KamenicaError::CorruptedSnapshot(
            "unexpected EOF reading f64",
        ));
    }
    let mut arr = [0u8; 8];
    arr.copy_from_slice(&bytes[*cur..*cur + 8]);
    *cur += 8;
    Ok(f64::from_le_bytes(arr))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blahut_arimoto_monotone_in_kappa_and_bayes_plausible() {
        let prior = vec![0.5, 0.3, 0.2];
        let payoffs = vec![
            vec![20.0, -10.0, -50.0],
            vec![5.0, 15.0, -8.0],
            vec![0.0, 2.0, 12.0],
            vec![4.9, 14.9, -8.1], // strictly dominated near-clone action gets compressed to 0!
        ];

        let low_cost = InattentionCompiler::new(prior.clone(), payoffs.clone(), 0.25, 800, 1e-13)
            .unwrap()
            .compile()
            .unwrap();
        let high_cost = InattentionCompiler::new(prior.clone(), payoffs, 25.0, 800, 1e-13)
            .unwrap()
            .compile()
            .unwrap();

        assert!(low_cost.converged && high_cost.converged);
        assert!(low_cost.mutual_information_nats > high_cost.mutual_information_nats);
        assert!(low_cost.expected_gross_utility > high_cost.expected_gross_utility);
        // Dominated action #3 is pruned out of active alphabet!
        assert!(!low_cost.active_actions.contains(&3));

        // Verify exact Bayes plausibility: sum_a P(a) * posterior[a][s] == prior[s]
        for (s, &prior_s) in prior.iter().enumerate() {
            let mut recon = 0.0_f64;
            for a in 0..4 {
                recon += low_cost.action_marginals[a] * low_cost.posteriors[a][s];
            }
            assert!((recon - prior_s).abs() < 1e-10);
        }
    }

    #[test]
    fn kamenica_gentzkow_prosecutor_judge_exact_concavification() {
        // Famous Kamenica & Gentzkow (2011) Prosecutor-Judge example:
        // Prior P(guilty=1) = 0.30, Judge convicts iff mu >= 0.50:
        // Optimal persuasion convicts w.p. 0.30 / 0.50 = 0.60 (2x honest 0.30, vs 0.00 uninformative!),
        // sending "convict" w.p. 1 on guilty and w.p. 3/7 on innocent!
        let eq = solve_binary_persuasion(0.30, 0.50).unwrap();
        assert!((eq.persuaded_approval_rate - 0.60).abs() < 1e-12);
        assert!((eq.prob_recommend_given_bad - 3.0 / 7.0).abs() < 1e-12);

        // Verify audit_disclosure detects the exact strategic persuasion rent!
        // Counts out of 1,000: 300 guilty -> [0 acquit, 300 convict]; 700 innocent -> [400 acquit, 300 convict]
        // Notice posterior on convict = 300 / 600 = 0.50; Judge payoff: convict=+10 on guilty, -9.9 on innocent (threshold ~0.4975)
        let counts = vec![vec![400, 0], vec![300, 300]];
        let rec_payoffs = vec![
            vec![0.0, 0.0],   // acquit
            vec![-9.9, 10.0], // convict (optimal when mu >= 9.9 / 19.9 = 0.49748)
        ];
        let snd_payoffs = vec![
            vec![0.0, 0.0],
            vec![1.0, 1.0], // sender always wants conviction/approval
        ];
        let rep =
            audit_disclosure(&counts, &rec_payoffs, &snd_payoffs, Some(&[0.70, 0.30])).unwrap();
        assert!(rep.prior_drift_tv < 1e-12); // 100% Bayes plausible (no outright lying!)
        assert!((rep.sender_channel_utility - 0.60).abs() < 1e-12);
        assert!((rep.sender_full_info_utility - 0.30).abs() < 1e-12);
        assert!((rep.sender_persuasion_gain - 0.30).abs() < 1e-12);
        assert!(rep.receiver_information_loss > 2.9);
    }
}
