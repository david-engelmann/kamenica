# kamenica examples

Every example here runs from a clone and prints the output shown below it. The Rust examples live in [crates/kamenica/examples](../crates/kamenica/examples); the Python examples are in this folder.

| Example | Shows | Run |
| :--- | :--- | :--- |
| [quickstart.rs](../crates/kamenica/examples/quickstart.rs) | The optimal channel at one attention price, binary persuasion, and a disclosure audit | `cargo run -p kamenica --example quickstart` |
| [frontier.rs](../crates/kamenica/examples/frontier.rs) | The rate-utility frontier over five attention prices, with each channel's duality gap | `cargo run -p kamenica --example frontier` |
| [quickstart.py](./quickstart.py) | The channel and persuasion steps through the Python binding | `./.venv/bin/python examples/quickstart.py` |
| [frontier.py](./frontier.py) | The frontier sweep through the Python binding | `./.venv/bin/python examples/frontier.py` |

## Rust

### quickstart

```bash
cargo run -p kamenica --example quickstart
```

```text
Active signals: [0, 1, 2] | MI: 1.050 bits | Net welfare: 8.635
Kamenica-Gentzkow approval rate: 0.60 (vs honest 0.30)
Sender persuasion gain: +0.30 | Receiver info loss: 2.97
```

The README's 30-second run explains each line.

### frontier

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

As the price of attention `kappa` rises, the channel carries fewer bits and keeps less gross utility; at 40 one more action drops out. The gap column is the duality-gap certificate for each solved channel.

## Python

Build the extension first, as described in [docs/benchmark.md](../docs/benchmark.md):

```bash
python3 -m venv .venv
./.venv/bin/pip install maturin
./.venv/bin/maturin develop --release --manifest-path crates/kamenica-py/Cargo.toml
```

Then:

```bash
./.venv/bin/python examples/quickstart.py
```

```text
Active actions: [0, 1, 2] | MI: 1.050 bits | Net welfare: 8.635
Kamenica-Gentzkow approval: 0.60 (vs honest 0.30)
```

```bash
./.venv/bin/python examples/frontier.py
```

```text
kappa   bits    gross    net      gap        active
0.25    1.157   10.600   10.400   0.00e+00   3
1.00    1.155   10.599   9.798    0.00e+00   3
2.50    1.050   10.455   8.635    0.00e+00   3
10.00   0.319   7.729    5.520    0.00e+00   3
40.00   0.025   4.289    3.595    1.33e-15   2
```

The frontier numbers match the Rust example. Python prints an exponent of zero as `e+00` where Rust prints `e0`.
