# Artificial Life Lab

A reproducible artificial-life simulation project for investigating how environmental conditions influence evolved behavior. The project aims to publish simulation code, experimental configurations, datasets, and analysis.

## Status

Early development. The initial model is a computational abstraction, not a validated biological model.

## Design goals

- Deterministic runs from versioned configuration and random seeds.
- Independent simulation replicates suitable for parallel execution.
- Portable execution on local machines and temporary cloud infrastructure.
- Verifiable exports before cloud resource deletion.
- Open data with documented schemas, assumptions, and limitations.

See [SPEC.md](SPEC.md) for the initial model and [docs/cloud-lifecycle.md](docs/cloud-lifecycle.md) for cloud safety requirements as they are implemented.
