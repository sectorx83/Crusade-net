# Crusade-net Simulator

Phase One's executable research component is a deterministic discrete-event simulator. It models task dependencies, heterogeneous CPU/GPU execution slots, node-local input data, direct network links and baseline scheduling policies.

## Run

```bash
cargo test --workspace
cargo run -p crusade-net-simulator
cargo run -p crusade-net-simulator -- --format=csv
```

The default output is one JSON record per scenario/policy pair. CSV mode prints a header and one row per pair, suitable for spreadsheet analysis and reproducible benchmark scripts.

## Workload suite

| Scenario | Intended pressure |
|---|---|
| `cpu-parallel` | Independent CPU tasks and unequal CPU capacity |
| `gpu-batch` | CPU preparation followed by a GPU-heavy queue |
| `dependency-chain` | Limited parallelism from a serial dependency path |
| `data-locality` | Remote input placement and asymmetric link costs |
| `mixed-dag` | CPU/GPU stages with dependencies and remote inputs |
| `network-constrained` | Large inputs over a low-bandwidth link |
| `reference-pipeline` | Original six-task comparison retained for continuity |

Every scenario is deterministic and is run against FIFO, round-robin, capability-aware and locality-aware policies.

## Model semantics

- Task durations are reference times at a normalized execution rate of 1.0.
- Node CPU/GPU speed factors scale compute duration. They are abstract model parameters, not benchmark-derived hardware ratings.
- CPU and GPU slots are accounted for independently.
- A task's declared input is transferred from its input node to the selected execution node. The model currently supports direct links only, not multi-hop routing.
- Dependencies gate task readiness. Intermediate dependency output sizes and placement are not yet modeled.
- Transfer time is added to the selected execution slot's busy time.
- Speedup compares simulated makespan with the sum of reference task durations. It is a model-relative metric, not a real machine speedup.

## Interpretation and limitations

This suite broadens scenario coverage; it does not yet model bandwidth contention between simultaneous transfers, memory contention, accelerator launch overhead, CPU/GPU shared-memory behavior, failures, checkpointing, live cluster membership, or dynamic task splitting. The locality policy remains a greedy estimate, not an optimal graph scheduler.

No scenario result is a physical hardware benchmark. Do not use these synthetic results to make hardware performance claims. Before architectural conclusions, calibrate model parameters against measured systems and compare with credible single-node and distributed baselines.
