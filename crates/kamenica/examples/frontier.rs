//! Sweep the rate-utility frontier for the quickstart problem and print the
//! duality-gap certificate at each attention price.
//!
//! Run with `cargo run -p kamenica --example frontier`.

use kamenica::InattentionCompiler;

fn main() -> Result<(), kamenica::KamenicaError> {
    let prior = vec![0.70, 0.20, 0.10];
    let payoffs = vec![
        vec![12.0, -8.0, -45.0],
        vec![3.0, 8.0, -5.0],
        vec![0.0, 1.0, 6.0],
        vec![2.8, 7.8, -5.2],
    ];
    let kappas = [0.25, 1.0, 2.5, 10.0, 40.0];
    let points = InattentionCompiler::frontier(prior, payoffs, &kappas, 600, 1e-12)?;
    println!("kappa   bits    gross    net      gap        active");
    for p in &points {
        println!(
            "{:<7.2} {:<7.3} {:<8.3} {:<8.3} {:<10.2e} {}",
            p.kappa,
            p.mutual_information_bits,
            p.expected_gross_utility,
            p.net_attentional_welfare,
            p.duality_gap,
            p.active_actions
        );
    }
    Ok(())
}
