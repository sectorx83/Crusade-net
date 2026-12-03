# Crusade-net Simulator

Deterministic discrete-event simulation of heterogeneous CPU/GPU clusters, task dependencies and network-aware placement.

## Run

```bash
cargo test --workspace
cargo run -p crusade-net-simulator
cargo run -p crusade-net-simulator -- --format=csv
cargo run -p crusade-net-simulator -- --sweep > sweep.csv
cargo run -p crusade-net-simulator -- --analyze-sweep > policy-summary.csv
```

## Parameter sweep

The `--sweep` mode runs a deterministic Cartesian experiment across all nine workload families and all five scheduling policies. The current matrix contains 48 cluster/workload configurations per scenario and 2,160 policy observations in total.

| Parameter | Values | Transformation |
|---|---|---|
| Link bandwidth | 0.5×, 1×, 2× | Multiplies every directed link's byte/ms capacity |
| Link latency | 0.5×, 1× | Multiplies every directed link's latency |
| CPU speed | 0.75×, 1.25× | Multiplies enabled and disabled CPU speed parameters |
| GPU speed | 0.75×, 1.25× | Multiplies enabled and disabled GPU speed parameters |
| Workload replicas | 1×, 2× | Duplicates the task DAG with isolated dependency IDs |

Every output row records the scenario, all five parameter values, policy, makespan, sequential baseline, speedup, efficiency, aggregate utilization, transferred bytes, transfer service time, network queue wait, completed task count and scheduling decisions. The CSV header is stable and can be used by external analysis scripts. Redirect standard output to a file to retain the full matrix.

## Policy analysis

The `--analyze-sweep` mode runs the same sweep and emits an aggregate CSV with one row per policy for the complete suite (`ALL`) and one row per policy for each workload family. It reports mean, median and nearest-rank p95 makespan; mean model-relative speedup and utilization; mean network queue wait; average makespan change relative to FIFO on matched parameter configurations; and the count/rate of configurations where a policy ties for the lowest makespan.

The FIFO comparison is paired by workload and every sweep parameter. Negative `mean_delta_vs_fifo_pct` indicates lower makespan than FIFO; positive values indicate higher makespan. A win is shared when multiple policies have makespans equal within a small numeric tolerance. This is descriptive analysis of the simulator's model, not statistical significance testing or measured hardware performance.

The replica axis increases task count while preserving each copy's internal dependency graph; it does not add cross-replica dependencies. Cluster topology and resource slot counts remain unchanged. All five policies are run against the exact same transformed cluster for each parameter point.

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

## Network and data semantics

- A task's external input is transferred from its declared input node to its selected execution node.
- A task may declare `output_bytes`. That output is produced on the node where the task executes.
- When a dependent task executes elsewhere, each nonzero dependency output is transferred to the consumer node before its computation begins.
- Transfers on the same directed link are serialized in deterministic dispatch order. A later transfer waits until the link reservation is free; this is the model's shared-bandwidth contention approximation.
- Transfers on different directed links may overlap. A task's data-ready time is the latest completion among its required link transfers.
- `transfer_time_ms` sums link service times (latency plus serialization); `network_queue_wait_ms` sums waits for previously reserved links.
- CPU/GPU utilization counts compute occupancy, not network waiting while a task's execution slot is reserved.

## Assumptions and limitations

This is a simplified reservation model, not packet-level network simulation. It does not yet model multi-hop routing, dynamic fair-share bandwidth, full-duplex/shared physical-medium coupling, packet loss, retransmission, network topology changes, caching, data replication, eviction, memory pressure, failures, checkpointing or live membership. Link reservations are created in scheduler dispatch order, not by a separate network scheduler.

Node speed factors are normalized model parameters, not hardware measurements. Speedup compares makespan with the sum of reference task durations; it is synthetic and must not be presented as measured hardware performance. The sweep explores sensitivity inside this model; it does not establish real-world speedup or validate the model against physical machines. Calibrate with measured systems and credible baselines before drawing architectural conclusions.
