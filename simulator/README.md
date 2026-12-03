# Crusade-net Simulator

Deterministic discrete-event simulation of heterogeneous CPU/GPU clusters, task dependencies and network-aware placement.

## Run

```bash
cargo test --workspace
cargo run -p crusade-net-simulator
cargo run -p crusade-net-simulator -- --format=csv
```

## Workload suite

| Scenario | Intended pressure |
|---|---|
| `cpu-parallel` | Independent CPU tasks and unequal CPU capacity |
| `gpu-batch` | CPU preparation followed by a GPU-heavy queue |
| `dependency-chain` | Limited parallelism from a serial dependency path |
| `data-locality` | Remote input placement and asymmetric link costs |
| `intermediate-data-dag` | Dependency outputs transferred to consumer nodes |
| `shared-link-contention` | Multiple transfers queued on the same directional link |
| `mixed-dag` | CPU/GPU stages with dependencies and remote inputs |
| `network-constrained` | Large inputs over a low-bandwidth link |
| `reference-pipeline` | Original six-task comparison retained for continuity |

Each scenario runs under FIFO, round-robin, capability-aware, locality-aware and cost-aware policies.

## Network and data semantics

- A task's external input is transferred from its declared input node to its selected execution node.
- A task may declare `output_bytes`. That output is produced on the node where the task executes.
- When a dependent task executes elsewhere, each nonzero dependency output is transferred to the consumer node before its computation begins.
- Transfers on the same directed link are serialized in deterministic dispatch order. A later transfer waits until the link reservation is free; this is the model's shared-bandwidth contention approximation.
- Transfers on different directed links may overlap. A task's data-ready time is the latest completion among its required link transfers.
- `transfer_time_ms` sums link service times (latency plus serialization); `network_queue_wait_ms` sums waits for previously reserved links.
- CPU/GPU utilization now counts compute occupancy, not network waiting while a task's execution slot is reserved.

## Assumptions and limitations

This is a simplified reservation model, not packet-level network simulation. It does not yet model multi-hop routing, dynamic fair-share bandwidth, full-duplex/shared physical-medium coupling, packet loss, retransmission, network topology changes, caching, data replication, memory pressure, or intermediate-output eviction. Link reservations are created in scheduler dispatch order, not by a separate network scheduler.

Node speed factors are normalized model parameters, not hardware measurements. Speedup compares makespan with the sum of reference task durations; it is synthetic and must not be presented as measured hardware performance. Calibrate with measured systems and credible baselines before drawing architectural conclusions.
