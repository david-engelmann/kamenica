//! Phase 2 v0.4.0 upgrade oracles for `kamenica`: the duality-gap
//! certificate on `OptimalChannel` and the `frontier(kappas)`
//! rate–utility sweep.
//!
//! The duality bound is recomputed independently from the returned
//! channel's own marginals and checked to (a) reproduce
//! `duality_gap + net_attentional_welfare`, (b) upper-bound the net
//! welfare of arbitrary feasible channels, and (c) vanish on
//! converged compiles. The frontier is checked for the rate–utility
//! monotonicity the theory requires and for both endpoint limits.

use kamenica::{InattentionCompiler, KamenicaError};

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

fn random_problem(
    rng: &mut SplitMix64,
    n_states: usize,
    n_actions: usize,
) -> (Vec<f64>, Vec<Vec<f64>>) {
    let mut raw: Vec<f64> = (0..n_states).map(|_| 0.05 + rng.unit()).collect();
    let tot: f64 = raw.iter().sum();
    for p in &mut raw {
        *p /= tot;
    }
    let payoffs = (0..n_actions)
        .map(|_| (0..n_states).map(|_| rng.range(-5.0, 10.0)).collect())
        .collect();
    (raw, payoffs)
}

/// Independent recomputation of the variational upper bound
/// kappa * E_s[log sum_a q(a) exp(U(a, s) / kappa)].
fn variational_bound(prior: &[f64], payoffs: &[Vec<f64>], kappa: f64, q: &[f64]) -> f64 {
    let n_actions = payoffs.len();
    let mut ub = 0.0;
    for s in 0..prior.len() {
        let m = (0..n_actions)
            .filter(|&a| q[a] > 0.0)
            .map(|a| payoffs[a][s])
            .fold(f64::NEG_INFINITY, f64::max);
        let z: f64 = (0..n_actions)
            .filter(|&a| q[a] > 0.0)
            .map(|a| q[a] * ((payoffs[a][s] - m) / kappa).exp())
            .sum();
        ub += prior[s] * (m + kappa * z.ln());
    }
    ub
}

/// Net welfare of an arbitrary feasible channel trans[a][s].
fn channel_value(prior: &[f64], payoffs: &[Vec<f64>], kappa: f64, trans: &[Vec<f64>]) -> f64 {
    let n_actions = trans.len();
    let n_states = prior.len();
    let mut gross = 0.0;
    let mut marginal = vec![0.0; n_actions];
    for a in 0..n_actions {
        for s in 0..n_states {
            gross += prior[s] * trans[a][s] * payoffs[a][s];
            marginal[a] += prior[s] * trans[a][s];
        }
    }
    let mut mi = 0.0;
    for a in 0..n_actions {
        for s in 0..n_states {
            let joint = prior[s] * trans[a][s];
            if joint > 0.0 && marginal[a] > 0.0 {
                mi += joint * (trans[a][s] / marginal[a]).ln();
            }
        }
    }
    gross - kappa * mi
}

#[test]
fn duality_gap_is_tight_and_bounds_random_channels() {
    let mut rng = SplitMix64(0xAE24_0001);
    for case in 0..200 {
        let n_states = 2 + (rng.next_u64() % 4) as usize;
        let n_actions = 2 + (rng.next_u64() % 5) as usize;
        let (prior, payoffs) = random_problem(&mut rng, n_states, n_actions);
        let kappa = rng.range(0.2, 5.0);
        let ch = InattentionCompiler::new(prior.clone(), payoffs.clone(), kappa, 600, 1e-12)
            .unwrap()
            .compile()
            .unwrap();
        assert!(
            ch.duality_gap >= 0.0,
            "case {case}: negative gap {}",
            ch.duality_gap
        );
        if ch.converged {
            assert!(
                ch.duality_gap <= 1e-6,
                "case {case}: converged gap {} too large",
                ch.duality_gap
            );
        }
        // (a) The certificate equals the independently recomputed
        // bound minus the channel's net welfare.
        let ub = variational_bound(&prior, &payoffs, kappa, &ch.action_marginals);
        assert!(
            (ub - ch.net_attentional_welfare - ch.duality_gap).abs() <= 1e-6,
            "case {case}: bound {ub} vs welfare {} + gap {}",
            ch.net_attentional_welfare,
            ch.duality_gap
        );
        // (b) The bound dominates arbitrary feasible channels.
        for _ in 0..10 {
            let mut trans = vec![vec![0.0; n_states]; n_actions];
            for s in 0..n_states {
                let mut col: Vec<f64> = (0..n_actions).map(|_| 0.01 + rng.unit()).collect();
                let tot: f64 = col.iter().sum();
                for v in &mut col {
                    *v /= tot;
                }
                for (row, &val) in trans.iter_mut().zip(col.iter()) {
                    row[s] = val;
                }
            }
            let v = channel_value(&prior, &payoffs, kappa, &trans);
            assert!(
                ub >= v - 1e-9,
                "case {case}: bound {ub} below feasible channel value {v}"
            );
        }
    }
}

#[test]
fn frontier_is_monotone_with_correct_endpoints() {
    let prior = vec![0.3, 0.45, 0.25];
    let payoffs = vec![
        vec![10.0, 0.0, 2.0],
        vec![0.0, 9.0, 3.0],
        vec![1.0, 2.0, 11.0],
        vec![4.0, 4.0, 4.0],
    ];
    let kappas = [0.01, 0.2, 0.8, 3.0, 12.0, 48.0];
    let pts = InattentionCompiler::frontier(prior, payoffs, &kappas, 600, 1e-12).unwrap();
    assert_eq!(pts.len(), kappas.len());
    for (p, &k) in pts.iter().zip(&kappas) {
        assert_eq!(p.kappa, k);
        assert!(
            p.duality_gap >= 0.0 && p.duality_gap <= 1e-6,
            "gap {} at kappa {k}",
            p.duality_gap
        );
    }
    for w in pts.windows(2) {
        assert!(
            w[1].mutual_information_nats <= w[0].mutual_information_nats + 1e-9,
            "MI rose from kappa {} to {}",
            w[0].kappa,
            w[1].kappa
        );
        assert!(
            w[1].net_attentional_welfare <= w[0].net_attentional_welfare + 1e-9,
            "net welfare rose from kappa {} to {}",
            w[0].kappa,
            w[1].kappa
        );
    }
    // Endpoint limits: kappa -> infinity pools everything
    // (no-information value), kappa -> 0 approaches full information.
    let probe = InattentionCompiler::new(
        vec![0.3, 0.45, 0.25],
        vec![
            vec![10.0, 0.0, 2.0],
            vec![0.0, 9.0, 3.0],
            vec![1.0, 2.0, 11.0],
            vec![4.0, 4.0, 4.0],
        ],
        1.0,
        600,
        1e-12,
    )
    .unwrap()
    .compile()
    .unwrap();
    let hi = pts.last().unwrap();
    assert!(
        hi.mutual_information_nats <= 1e-6,
        "MI at kappa 48: {}",
        hi.mutual_information_nats
    );
    assert!(
        (hi.net_attentional_welfare - probe.no_info_utility).abs() <= 1e-6,
        "net {} vs no-info {}",
        hi.net_attentional_welfare,
        probe.no_info_utility
    );
    let lo = pts.first().unwrap();
    assert!(
        (lo.net_attentional_welfare - probe.full_info_utility).abs() <= 0.02,
        "net {} vs full-info {}",
        lo.net_attentional_welfare,
        probe.full_info_utility
    );
}

#[test]
fn frontier_points_match_compile_and_validation_fires() {
    let prior = vec![0.5, 0.5];
    let payoffs = vec![vec![3.0, 0.0], vec![0.0, 2.0]];
    let pts =
        InattentionCompiler::frontier(prior.clone(), payoffs.clone(), &[0.7], 600, 1e-12).unwrap();
    let ch = InattentionCompiler::new(prior.clone(), payoffs.clone(), 0.7, 600, 1e-12)
        .unwrap()
        .compile()
        .unwrap();
    assert_eq!(pts[0].net_attentional_welfare, ch.net_attentional_welfare);
    assert_eq!(pts[0].duality_gap, ch.duality_gap);
    assert_eq!(pts[0].active_actions, ch.active_actions.len());

    let err =
        InattentionCompiler::frontier(prior.clone(), payoffs.clone(), &[], 600, 1e-12).unwrap_err();
    assert_eq!(err, KamenicaError::EmptyKappaSweep);
    let err =
        InattentionCompiler::frontier(prior.clone(), payoffs.clone(), &[1.0, -2.0], 600, 1e-12)
            .unwrap_err();
    assert!(matches!(err, KamenicaError::InvalidInfoCost(_)));
    let err = InattentionCompiler::frontier(prior, payoffs, &[f64::NAN], 600, 1e-12).unwrap_err();
    assert!(matches!(err, KamenicaError::InvalidInfoCost(_)));
}
