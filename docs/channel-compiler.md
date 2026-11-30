# Channel compiler

`InattentionCompiler` solves the rational inattention problem of Sims (2003) and Matejka and McKay (2015) for a finite state space and a finite action set. The receiver pays a price `kappa` per nat of mutual information between the state and the signal it acts on. The compiler returns the channel that maximizes expected payoff minus that cost.

## Inputs

| Argument | Shape | Requirement |
| :--- | :--- | :--- |
| `prior` | `[num_states]` | Finite, strictly positive, sums to 1 within `1e-6` |
| `payoffs` | `[num_actions][num_states]` | Non-empty, every row as long as the prior, finite entries |
| `info_cost_per_nat` | scalar | Finite and greater than 0. This is `kappa` |
| `max_iter` | integer | Greater than 0 |
| `tol` | scalar | Finite and strictly between 0 and 1 |

Invalid input returns a `KamenicaError` variant (a `ValueError` in Python). Nothing panics on bad input.

## Output

`compile()` returns an `OptimalChannel`.

| Field | Meaning |
| :--- | :--- |
| `transition[action][state]` | Probability of recommending `action` in `state` |
| `action_marginals[action]` | Unconditional probability of each recommendation |
| `posteriors[action][state]` | Receiver belief about the state after each recommendation |
| `active_actions` | Actions with probability at least `1e-4` |
| `mutual_information_nats`, `mutual_information_bits` | Information the channel carries |
| `expected_gross_utility` | Expected payoff before the attention cost |
| `attention_cost` | `kappa * mutual_information_nats` |
| `net_attentional_welfare` | Gross utility minus attention cost |
| `duality_gap` | Certificate described below |
| `full_info_utility`, `no_info_utility` | Payoff with the exact state, and with the prior alone |
| `iterations`, `converged` | Solver diagnostics |

Actions that are strictly dominated in every state are removed before iterating, since they get zero probability at every `kappa`.

## Duality certificate

For any strictly positive action marginal `q`, the quantity

```text
kappa * E_s[ log sum_a q(a) exp(U(a, s) / kappa) ]
```

is an upper bound on the net welfare of every feasible channel. `duality_gap` is that bound, evaluated at the channel's own marginals, minus the channel's net welfare. It is nonnegative and is zero at the Blahut-Arimoto fixed point, so a small gap certifies that the returned channel is close to optimal without a second solve.

## Frontier sweep

`InattentionCompiler::frontier(prior, payoffs, kappas, max_iter, tol)` compiles the optimal channel at each price in `kappas` and returns one `FrontierPoint` per price, in the order given. An empty `kappas` returns `KamenicaError::EmptyKappaSweep`.

At exact optima, mutual information and net welfare are both non-increasing in `kappa`. The frontier runs from the full-information value as `kappa` goes to 0 toward the no-information value as `kappa` grows.

```bash
cargo run -p kamenica --example frontier
```

```text
kappa   bits    gross    net      gap        active
0.25    1.157   10.600   10.400   0.00e0     3
1.00    1.155   10.599   9.798    0.00e0     3
2.50    1.050   10.455   8.635    0.00e0     3
10.00   0.319   7.729    5.520    0.00e0     3
40.00   0.025   4.289    3.595    1.33e-15   2
```

In Python the same sweep is `kamenica.frontier(prior, payoffs, kappas)`, and `kamenica.compile_batch(workloads, info_cost_per_nat)` compiles many problems at one price with the GIL released.

## Snapshots

`to_bytes()` writes the configuration (prior, payoffs, price, and solver settings) as a little-endian binary snapshot with a magic header. `from_bytes()` reads it back and re-runs validation. In Python the compiler pickles through the same format.
