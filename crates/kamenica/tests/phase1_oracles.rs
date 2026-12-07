//! Phase 1 correctness hardening (brief §5, gates G1–G4) for `kamenica`.
//!
//! Randomized SplitMix64 oracles: the Blahut–Arimoto rational-inattention
//! compiler is checked against a brute-force grid search over the channel
//! simplex on 2x2 games, its objective is verified non-decreasing in the
//! iteration cap, the binary persuasion solver is checked against the
//! Kamenica–Gentzkow concave-envelope closed form on 1,000 random
//! instances, and the snapshot decoder is fuzzed with 10,000 mutations
//! that must never panic.

use kamenica::{solve_binary_persuasion, InattentionCompiler};

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % (n as u64)) as usize
    }
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

fn net_welfare(prior: &[f64], payoffs: &[Vec<f64>], kappa: f64, trans: &[Vec<f64>]) -> f64 {
    // trans[a][s] = P(a | s); gross utility minus kappa * I(S; A) in nats.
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
fn persuasion_matches_concave_envelope_on_1000_random_instances() {
    let mut rng = SplitMix64(0xAE22_0001);
    for _ in 0..1_000 {
        let prior = 0.02 + 0.96 * rng.unit();
        let threshold = 0.02 + 0.96 * rng.unit();
        let eq = solve_binary_persuasion(prior, threshold).unwrap();
        // Concave envelope of v(mu) = 1{mu >= tau} at the prior.
        let expected_rate = if prior >= threshold {
            1.0
        } else {
            prior / threshold
        };
        assert!(
            (eq.persuaded_approval_rate - expected_rate).abs() <= 1e-12,
            "prior {prior} tau {threshold}: rate {} vs envelope {expected_rate}",
            eq.persuaded_approval_rate
        );
        // Bayes plausibility: approval probability decomposes over states.
        let decomposed =
            prior * eq.prob_recommend_given_good + (1.0 - prior) * eq.prob_recommend_given_bad;
        assert!((decomposed - eq.persuaded_approval_rate).abs() <= 1e-12);
        if prior < threshold {
            // Posterior after a recommendation sits exactly at the threshold.
            let posterior = prior / decomposed;
            assert!(
                (posterior - threshold).abs() <= 1e-9,
                "posterior {posterior} vs tau {threshold}"
            );
            assert_eq!(eq.uninformative_approval_rate, 0.0);
        } else {
            assert_eq!(eq.prob_recommend_given_bad, 1.0);
            assert_eq!(eq.uninformative_approval_rate, 1.0);
        }
        assert!((eq.honest_approval_rate - prior).abs() <= 1e-15);
    }
}

#[test]
fn ri_compiler_matches_bruteforce_grid_on_2x2_games() {
    let mut rng = SplitMix64(0xAE22_0002);
    for case in 0..60 {
        let p0 = 0.25 + 0.5 * rng.unit();
        let prior = vec![p0, 1.0 - p0];
        let payoffs: Vec<Vec<f64>> = (0..2)
            .map(|_| (0..2).map(|_| rng.range(-5.0, 10.0)).collect())
            .collect();
        let kappa = rng.range(0.3, 3.0);
        let compiler =
            InattentionCompiler::new(prior.clone(), payoffs.clone(), kappa, 2_000, 1e-12).unwrap();
        let channel = compiler.compile().unwrap();
        assert!(channel.converged, "case {case} did not converge");
        // Engine's reported fields recompute from its own transition matrix.
        let recomputed = net_welfare(&prior, &payoffs, kappa, &channel.transition);
        assert!(
            (recomputed - channel.net_attentional_welfare).abs() <= 1e-9,
            "case {case}: reported net {} vs recomputed {recomputed}",
            channel.net_attentional_welfare
        );
        // Brute-force grid over (P(a0|s0), P(a0|s1)) at 0.02 resolution.
        let mut best = f64::NEG_INFINITY;
        for i in 0..=50 {
            for j in 0..=50 {
                let (x, y) = (i as f64 / 50.0, j as f64 / 50.0);
                let trans = vec![vec![x, y], vec![1.0 - x, 1.0 - y]];
                best = best.max(net_welfare(&prior, &payoffs, kappa, &trans));
            }
        }
        assert!(
            channel.net_attentional_welfare >= best - 0.05,
            "case {case}: engine {} below grid best {best}",
            channel.net_attentional_welfare
        );
    }
}

#[test]
fn blahut_arimoto_objective_nondecreasing_in_iteration_cap() {
    let mut rng = SplitMix64(0xAE22_0003);
    for _ in 0..25 {
        let n_states = 2 + rng.below(3);
        let mut prior: Vec<f64> = (0..n_states).map(|_| 0.1 + rng.unit()).collect();
        let tot: f64 = prior.iter().sum();
        prior.iter_mut().for_each(|p| *p /= tot);
        let n_actions = 2 + rng.below(3);
        let payoffs: Vec<Vec<f64>> = (0..n_actions)
            .map(|_| (0..n_states).map(|_| rng.range(-5.0, 15.0)).collect())
            .collect();
        let kappa = rng.range(0.2, 2.0);
        let mut prev = f64::NEG_INFINITY;
        for cap in [1usize, 2, 4, 8, 16, 32, 64, 128, 256] {
            let compiler =
                InattentionCompiler::new(prior.clone(), payoffs.clone(), kappa, cap, 1e-13)
                    .unwrap();
            let channel = compiler.compile().unwrap();
            assert!(
                channel.net_attentional_welfare >= prev - 1e-9,
                "objective fell at cap {cap}: {} < {prev}",
                channel.net_attentional_welfare
            );
            prev = channel.net_attentional_welfare;
        }
    }
}

#[test]
fn channel_probability_consistency_on_random_games() {
    let mut rng = SplitMix64(0xAE22_0004);
    for _ in 0..200 {
        let n_states = 2 + rng.below(4);
        let mut prior: Vec<f64> = (0..n_states).map(|_| 0.05 + rng.unit()).collect();
        let tot: f64 = prior.iter().sum();
        prior.iter_mut().for_each(|p| *p /= tot);
        let n_actions = 2 + rng.below(4);
        let payoffs: Vec<Vec<f64>> = (0..n_actions)
            .map(|_| (0..n_states).map(|_| rng.range(-10.0, 20.0)).collect())
            .collect();
        let kappa = rng.range(0.1, 5.0);
        let ch = InattentionCompiler::new(prior.clone(), payoffs, kappa, 5_000, 1e-12)
            .unwrap()
            .compile()
            .unwrap();
        for s in 0..n_states {
            let col: f64 = ch.transition.iter().map(|row| row[s]).sum();
            assert!(
                (col - 1.0).abs() <= 1e-9,
                "transition column {s} sums {col}"
            );
        }
        for a in 0..n_actions {
            let m: f64 = (0..n_states).map(|s| prior[s] * ch.transition[a][s]).sum();
            assert!(
                (m - ch.action_marginals[a]).abs() <= 1e-9,
                "marginal mismatch"
            );
            if ch.action_marginals[a] > 1e-12 {
                for (s, &p_s) in prior.iter().enumerate() {
                    let post = p_s * ch.transition[a][s] / ch.action_marginals[a];
                    assert!(
                        (post - ch.posteriors[a][s]).abs() <= 1e-9,
                        "posterior mismatch"
                    );
                }
            }
        }
        assert!(ch.no_info_utility <= ch.expected_gross_utility + 1e-9);
        assert!(ch.expected_gross_utility <= ch.full_info_utility + 1e-9);
        assert!(ch.mutual_information_nats <= ch.state_entropy_nats + 1e-9);
        assert!(
            (ch.mutual_information_bits - ch.mutual_information_nats / std::f64::consts::LN_2)
                .abs()
                <= 1e-9
        );
        assert!(
            (ch.net_attentional_welfare - (ch.expected_gross_utility - ch.attention_cost)).abs()
                <= 1e-9
        );
    }
}

#[test]
fn dominated_actions_get_zero_mass() {
    let prior = vec![0.5, 0.5];
    let payoffs = vec![vec![10.0, 0.0], vec![0.0, 10.0], vec![-1.0, -1.0]];
    let ch = InattentionCompiler::new(prior, payoffs, 0.5, 5_000, 1e-12)
        .unwrap()
        .compile()
        .unwrap();
    assert!(ch.transition[2].iter().all(|&p| p <= 1e-9));
    assert!(!ch.active_actions.contains(&2));
}

#[test]
fn extreme_kappa_limits() {
    let prior = vec![0.4, 0.6];
    let payoffs = vec![vec![10.0, 0.0], vec![0.0, 10.0]];
    let cheap = InattentionCompiler::new(prior.clone(), payoffs.clone(), 0.01, 5_000, 1e-12)
        .unwrap()
        .compile()
        .unwrap();
    assert!((cheap.expected_gross_utility - cheap.full_info_utility).abs() <= 0.05);
    let dear = InattentionCompiler::new(prior, payoffs, 1_000.0, 5_000, 1e-12)
        .unwrap()
        .compile()
        .unwrap();
    assert!(
        dear.mutual_information_nats <= 0.01,
        "MI at huge kappa: {}",
        dear.mutual_information_nats
    );
    assert!((dear.expected_gross_utility - dear.no_info_utility).abs() <= 0.05);
}

#[test]
fn from_bytes_mutation_fuzz_never_panics() {
    let mut rng = SplitMix64(0xAE22_0005);
    let compiler = InattentionCompiler::new(
        vec![0.3, 0.7],
        vec![vec![1.0, 2.0], vec![3.0, 0.5]],
        1.25,
        500,
        1e-10,
    )
    .unwrap();
    let original = compiler.to_bytes();
    assert!(InattentionCompiler::from_bytes(&original).is_ok());
    for _ in 0..10_000 {
        let mut mutated = original.clone();
        match rng.below(3) {
            0 => {
                let pos = rng.below(mutated.len());
                mutated[pos] ^= 1u8 << rng.below(8);
            }
            1 => {
                let cut = rng.below(mutated.len());
                mutated.truncate(cut);
            }
            _ => {
                let pos = rng.below(mutated.len());
                mutated[pos] = rng.next_u64() as u8;
            }
        }
        let _ = InattentionCompiler::from_bytes(&mutated);
    }
    for len in 0..48 {
        let junk: Vec<u8> = (0..len).map(|_| rng.next_u64() as u8).collect();
        let _ = InattentionCompiler::from_bytes(&junk);
    }
}

#[test]
fn snapshot_roundtrip_preserves_solution() {
    let compiler = InattentionCompiler::new(
        vec![0.2, 0.3, 0.5],
        vec![vec![5.0, -1.0, 0.0], vec![0.0, 4.0, 1.0]],
        0.75,
        1_000,
        1e-12,
    )
    .unwrap();
    let restored = InattentionCompiler::from_bytes(&compiler.to_bytes()).unwrap();
    assert_eq!(restored.to_bytes(), compiler.to_bytes());
    let a = compiler.compile().unwrap();
    let b = restored.compile().unwrap();
    assert!((a.net_attentional_welfare - b.net_attentional_welfare).abs() <= 1e-12);
}

#[test]
fn validation_errors_are_structured() {
    assert!(InattentionCompiler::new(vec![], vec![vec![1.0]], 1.0, 10, 1e-6).is_err());
    assert!(InattentionCompiler::new(vec![0.5, 0.6], vec![vec![1.0, 2.0]], 1.0, 10, 1e-6).is_err());
    assert!(
        InattentionCompiler::new(vec![-0.5, 1.5], vec![vec![1.0, 2.0]], 1.0, 10, 1e-6).is_err()
    );
    assert!(InattentionCompiler::new(vec![1.0], vec![vec![1.0, 2.0]], 1.0, 10, 1e-6).is_err());
    assert!(InattentionCompiler::new(vec![1.0], vec![vec![f64::NAN]], 1.0, 10, 1e-6).is_err());
    assert!(InattentionCompiler::new(vec![1.0], vec![vec![1.0]], 0.0, 10, 1e-6).is_err());
    assert!(InattentionCompiler::new(vec![1.0], vec![vec![1.0]], -1.0, 10, 1e-6).is_err());
    assert!(InattentionCompiler::new(vec![1.0], vec![vec![1.0]], 1.0, 0, 1e-6).is_err());
    assert!(InattentionCompiler::new(vec![1.0], vec![vec![1.0]], 1.0, 10, 0.0).is_err());
    assert!(InattentionCompiler::new(vec![1.0], vec![vec![1.0]], 1.0, 10, 1.0).is_err());
    // Domain is [0, 1) for both arguments: 0.0 is a degenerate but
    // well-defined prior (rate 0, no division by the threshold occurs
    // because the prior >= threshold branch or a zero numerator applies).
    let degenerate = solve_binary_persuasion(0.0, 0.5).unwrap();
    assert_eq!(degenerate.persuaded_approval_rate, 0.0);
    assert!(solve_binary_persuasion(1.0, 0.5).is_err());
    assert!(solve_binary_persuasion(0.5, 1.0).is_err());
    assert!(solve_binary_persuasion(-0.1, 0.5).is_err());
    assert!(solve_binary_persuasion(f64::NAN, 0.5).is_err());
}

#[test]
fn audit_disclosure_extremes() {
    // Perfect disclosure: signals == states, MI equals state entropy.
    let counts = vec![vec![500, 0], vec![0, 500]];
    let rp = vec![vec![0.0, 0.0], vec![0.0, 10.0]];
    let sp = vec![vec![1.0, 1.0], vec![1.0, 1.0]];
    let rep = kamenica::audit_disclosure(&counts, &rp, &sp, None).unwrap();
    assert!((rep.mutual_information_nats - std::f64::consts::LN_2).abs() <= 1e-9);
    assert!((rep.informativeness_ratio - 1.0).abs() <= 1e-9);
    assert_eq!(rep.total_observations, 1000);
    // Fully pooled: one signal only, MI = 0.
    let pooled = vec![vec![500, 500]];
    let rep2 = kamenica::audit_disclosure(&pooled, &rp, &sp, None).unwrap();
    assert!(rep2.mutual_information_nats.abs() <= 1e-12);
    // Invalid inputs.
    assert!(kamenica::audit_disclosure(&[], &rp, &sp, None).is_err());
    assert!(kamenica::audit_disclosure(&[vec![0, 0]], &rp, &sp, None).is_err());
    assert!(kamenica::audit_disclosure(&counts, &rp, &sp, Some(&[0.5, 0.6])).is_err());
}

#[test]
fn snapshot_rejects_inflated_state_count_header() {
    let mut bad = Vec::from(*b"KM01");
    bad.extend_from_slice(&1.0_f64.to_le_bytes()); // kappa
    bad.extend_from_slice(&100_u64.to_le_bytes()); // max_iter
    bad.extend_from_slice(&1e-6_f64.to_le_bytes()); // tol
    bad.extend_from_slice(&10_000_u64.to_le_bytes()); // k_states
    assert!(matches!(
        InattentionCompiler::from_bytes(&bad),
        Err(kamenica::KamenicaError::CorruptedSnapshot(_))
    ));
}
