# kamenica documentation

Plain-English overview and quickstart live in [../README.md](../README.md).

## Install

```sh
pip install kamenica   # Python 3.9+ (prebuilt wheels)
cargo add kamenica   # Rust
```

| Page | Read it for |
| :--- | :--- |
| [channel-compiler.md](./channel-compiler.md) | Inputs, outputs, and guarantees of `InattentionCompiler`, the frontier sweep, and the duality certificate |
| [persuasion.md](./persuasion.md) | The binary persuasion solver and the disclosure audit, with field meanings |
| [benchmark.md](./benchmark.md) | Building the Python extension and reproducing the README benchmark |

The API reference is the rustdoc for the `kamenica` crate. Build it locally with `cargo doc -p kamenica --no-deps --open`.

Runnable examples live in [crates/kamenica/examples](../crates/kamenica/examples) for Rust and [examples](../examples) for Python. [examples/README.md](../examples/README.md) lists each one with the command to run it and its output.
