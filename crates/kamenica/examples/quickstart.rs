use kamenica::{audit_disclosure, solve_binary_persuasion, InattentionCompiler};

fn main() -> Result<(), kamenica::KamenicaError> {
    let prior = vec![0.70, 0.20, 0.10];
    let payoffs = vec![
        vec![12.0, -8.0, -45.0],
        vec![3.0, 8.0, -5.0],
        vec![0.0, 1.0, 6.0],
        vec![2.8, 7.8, -5.2],
    ];
    let compiler = InattentionCompiler::new(prior, payoffs, 2.5, 600, 1e-12)?;
    let ch = compiler.compile()?;
    println!(
        "Active signals: {:?} | MI: {:.3} bits | Net welfare: {:.3}",
        ch.active_actions, ch.mutual_information_bits, ch.net_attentional_welfare
    );

    let kg = solve_binary_persuasion(0.30, 0.50)?;
    println!(
        "Kamenica-Gentzkow approval rate: {:.2} (vs honest {:.2})",
        kg.persuaded_approval_rate, kg.honest_approval_rate
    );

    let audit = audit_disclosure(
        &[vec![400, 0], vec![300, 300]],
        &[vec![0.0, 0.0], vec![-9.9, 10.0]],
        &[vec![0.0, 0.0], vec![1.0, 1.0]],
        Some(&[0.70, 0.30]),
    )?;
    println!(
        "Sender persuasion gain: +{:.2} | Receiver info loss: {:.2}",
        audit.sender_persuasion_gain, audit.receiver_information_loss
    );
    Ok(())
}
