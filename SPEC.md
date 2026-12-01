# Model specification — v0.1 baseline

This is an artificial evolutionary model, not a validated model of biological life.

## State and time

A bounded square lattice with periodic boundaries contains renewable resource units and mobile individuals. Each individual has a position, energy and heritable policy consisting of five unsigned integer weights (stay, north, east, south, west). Time is discrete. All state transitions use integer arithmetic.

At each tick, resources regenerate up to capacity of 16 per cell; existing individuals act in birth order. Each pays one energy unit, samples a movement action proportional to its weights, moves on the torus, and consumes up to four resource units without exceeding energy capacity of 32. Individuals at zero energy after paying maintenance die before feeding. Initial individuals have 16 energy, uniformly sampled positions and weights sampled from 1 through 16. Individuals with at least 24 energy may reproduce if capacity permits: a child receives 12 energy from its parent and inherits the policy with independent per-weight mutation probability 1/16. Mutations change a weight by one, bounded to [1,255]. Children first act on the following tick. Population capacity is an explicit modeling assumption, not an emergent ecological property.

## Reproducibility

SplitMix64 with wrapping 64-bit arithmetic provides the pseudo-random stream. The seed, model version, parameters, and code revision identify a run. Execution order within a world is fixed; independent worlds may be parallelized later. Integer modulo sampling has a negligible but nonzero distribution bias. No wall-clock time participates in the simulation.

## Initial experiment

Vary resource regeneration and use multiple independent seeds. Record population, total resource, total energy, births and deaths at fixed intervals, including extinction. Compare against a no-mutation control in a later version. Do not infer cooperation, intelligence or biological validity from this baseline.

## Scope

The first implementation is deliberately small: no neural networks, sensing, crossover, checkpointing, or parallel runner yet. Those are subsequent model versions. CSV is the initial interchange format; schema and version accompany published data.
