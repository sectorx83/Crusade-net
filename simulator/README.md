# Crusade-net Simulator

Phase One's first executable component is a deterministic discrete-event simulator. It models task dependencies, heterogeneous CPU/GPU execution slots, node-local input data, direct network links and baseline scheduling policies.

## Run

```bash
cargo run -p crusade-net-simulator
cargo test -p crusade-net-simulator
```

The executable prints one JSON report per policy: FIFO, round-robin, capability-aware and locality-aware.

## Model semantics

- Task durations are reference times at a normalized execution rate of 1.0.
- Node CPU/GPU speed factors scale compute duration. They are abstract model parameters, not benchmark-derived hardware ratings.
- CPU and GPU slots are accounted for independently.
- A task's declared input is transferred from its input node to the selected execution node. The first version models direct links only, not multi-hop routing.
- Dependencies gate task readiness. Intermediate dependency output sizes and placement are not yet modeled.
- Transfer time is added to the selected execution slot's busy time.
- Speedup compares simulated makespan with the sum of reference task durations. It is a model-relative metric, not a real machine speedup.

## Explicit omissions

No memory contention, GPU launch overhead, CPU/GPU shared-memory behavior, failures, checkpointing, live cluster membership, multi-hop routing, or dynamic task splitting. The current locality policy is a simple greedy estimate, not an optimal graph scheduler.

Do not use these synthetic results to make hardware performance claims. The simulator must be validated against known small cases before it is used to justify architecture decisions.
