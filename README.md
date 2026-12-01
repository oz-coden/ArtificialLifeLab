# Artificial Life Lab

Reproducible artificial-life simulations and open evolutionary datasets.

## Status

Early baseline implementation: a deterministic integer lattice model with renewable resources, heritable movement weights, reproduction and mutation. It is not a validated biological model.

## Quick start

Install stable Rust, then run:

```sh
cargo test
cargo run --release -- 42 10000 64 100 2000 1 > run.csv
```

Arguments: seed, ticks, lattice side, initial population, population capacity, resource regeneration per tick. CSV rows include model version, parameters and cumulative births/deaths. Record the source commit and compiler version with published runs.

See [SPEC.md](SPEC.md) and [cloud lifecycle](docs/cloud-lifecycle.md). Parallel experiments, neural policies, checkpointing, and cloud automation are planned, not yet implemented. Code is intended to be MIT licensed; datasets will carry their own explicit licenses.
