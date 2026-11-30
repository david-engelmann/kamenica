# Persuasion solver and disclosure audit

## Binary persuasion

`solve_binary_persuasion(prior, receiver_threshold)` solves the Kamenica and Gentzkow (2011) problem with two states. The state is good with probability `prior`. The receiver approves when its posterior that the state is good is at least `receiver_threshold`. The sender wants approval and commits to a recommendation policy in advance.

Both arguments must lie in the open interval (0, 1).

| Field | Meaning |
| :--- | :--- |
| `prob_recommend_given_good` | Probability of recommending approval in the good state, always 1 at the optimum |
| `prob_recommend_given_bad` | Probability of recommending approval in the bad state |
| `persuaded_approval_rate` | Approval rate under the optimal policy, `min(1, prior / threshold)` |
| `honest_approval_rate` | Approval rate under full disclosure, equal to `prior` |
| `uninformative_approval_rate` | 1 if `prior >= threshold`, else 0 |
| `false_approval_inflation` | Probability that a bad state gets approved |

With `prior = 0.30` and `threshold = 0.50` the optimal policy approves 60 percent of the time while only 30 percent of states are good, as the quickstart prints.

## Disclosure audit

`audit_disclosure(counts, receiver_payoffs, sender_payoffs, reference_prior)` takes an observed table `counts[signal][state]`, for example how often a summarizer said each label when each true outcome occurred, and measures what that channel did to the receiver and the sender.

| Argument | Shape | Requirement |
| :--- | :--- | :--- |
| `counts` | `[num_signals][num_states]` | Non-empty, rectangular, positive total |
| `receiver_payoffs` | `[num_actions][num_states]` | Finite, same number of states as `counts` |
| `sender_payoffs` | `[num_actions][num_states]` | Same shape as `receiver_payoffs` |
| `reference_prior` | `[num_states]` or none | Nonnegative, sums to 1 within `1e-6` |

The receiver is assumed to take its best action for each signal posterior.

| Field | Meaning |
| :--- | :--- |
| `empirical_prior`, `signal_marginals`, `signal_posteriors` | Frequencies read from the table |
| `mutual_information_nats`, `state_entropy_nats` | Information in the signals, and the most there could be |
| `informativeness_ratio` | Their ratio, clamped to [0, 1] |
| `prior_drift_tv` | Total variation distance from `reference_prior`, or 0 when none is given |
| `receiver_realized_utility` | Receiver payoff when best-responding to the signals |
| `receiver_full_info_utility`, `receiver_no_info_utility` | Receiver payoff with the exact state, and with the prior alone |
| `receiver_information_loss` | Full-information payoff minus realized payoff, floored at 0 |
| `sender_channel_utility`, `sender_full_info_utility` | Sender payoff under the observed channel and under full disclosure |
| `sender_persuasion_gain` | Channel payoff minus full-disclosure payoff. Positive values mean the coarsening favored the sender |

The quickstart audit reports a sender gain of 0.30 and a receiver loss of 2.97 for a summarizer that puts 300 of its 700 bad outcomes under the same label as all 300 good ones.
