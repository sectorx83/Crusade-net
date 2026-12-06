# Crusade-net Simulator

Deterministic discrete-event simulation of heterogeneous CPU/GPU clusters, task dependencies and network-aware placement.

## Run

```bash
cargo test --workspace
cargo run -p crusade-net-simulator
cargo run -p crusade-net-simulator -- --format=csv
cargo run -p crusade-net-simulator -- --sweep > sweep.csv
cargo run -p crusade-net-simulator -- --analyze-sweep > policy-summary.csv
cargo run -p crusade-net-simulator -- --calibrate calibration.csv > calibrated-results.csv
```

## Hardware calibration profiles

Calibration profiles let a researcher replace normalized node and link parameters with values derived from measurements on actual test machines. The simulator does not generate calibration data. You must measure the same representative CPU/GPU task and network transfer on the target hardware, record the observations, and retain the raw benchmark details separately.

The profile is headerless CSV with one record per measurement:

```csv
# resource,node-or-source,target-or-reference,measured,latency
cpu,node-a,100.0,52.0
gpu,node-b,100.0,18.0
link,node-a,node-b,100000000,850.0,2.0
```

Exact row formats:
- `cpu,<node_id>,<reference_task_ms>,<measured_task_ms>`
- `gpu,<node_id>,<reference_task_ms>,<measured_task_ms>`
- `link,<from_node>,<to_node>,<bytes>,<elapsed_ms>,<measured_latency_ms>`

CPU/GPU speed is scaled by reference task time divided by measured task time. Link bandwidth is estimated as bytes divided by elapsed time minus measured latency; the supplied latency replaces the model latency for that directed link. Reverse-direction links require their own measurements. Blank lines and lines beginning with `#` are ignored. Values must be finite and physically meaningful; unknown nodes/links and unsupported resource types are rejected.

The `--calibrate` command applies the profile to the built-in heterogeneous reference pipeline and reports all five scheduling policies. Profile identifiers therefore need to match that scenario's `node-a` and `node-b` nodes and directed links. This first calibration interface is intentionally narrow; it is a validation path for measured profiles, not an automatic hardware discovery agent.

## Parameter sweep and policy analysis

The `--sweep` mode runs nine workload families across five policies and a 48-point Cartesian matrix: bandwidth (0.5×, 1×, 2×), latency (0.5×, 1×), CPU speed (0.75×, 1.25×), GPU speed (0.75×, 1.25×) and task-graph replicas (1×, 2×). This yields 2,160 policy observations.

The `--analyze-sweep` mode reports per-policy mean, median and nearest-rank p95 makespan; model-relative speedup and utilization; network queue wait; matched makespan change against FIFO; and best-makespan wins including ties. It is descriptive model analysis, not statistical significance testing.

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

## Assumptions and limitations

The simulator models direct directed links with a simplified single-reservation server, not packet-level networking. It does not yet model multi-hop routing, dynamic fair-share bandwidth, physical-medium coupling, loss/retransmission, caching, memory pressure, failures, checkpointing or live membership.

Calibration quality depends on benchmark representativeness, warm-up, thermal state, power limits, driver/runtime versions, background load, sample count and measurement methodology. A single timing is not a robust hardware profile. Repeat measurements, report dispersion, pin workload versions and preserve raw observations before using results for research claims. The current importer accepts one aggregate sample per entry and does not calculate confidence intervals.

Synthetic speedups and normalized defaults are not physical measurements. Calibrated results are only as valid as their measurement inputs and model assumptions.
\n## Versioned workload contract (initial API)\n\nThe `contract` module provides an in-process Rust v1 contract. `WorkloadContract::validate` checks version, bounded graph dimensions, identifier syntax, unique IDs and directed links, dependency references, duplicate edges, cycles, node resource speeds and link parameters. `WorkloadContract::compile` deterministically maps validated descriptors into the simulator's existing `Cluster` model; it does not introduce a second execution model.\n\nLimits are 256 nodes, 65,536 directed links, 100,000 tasks, 1,000,000 dependency edges and 128-byte ASCII identifiers. The compiler preserves descriptor order and task IDs. Version 1 is not yet a JSON/protobuf wire format and must not be treated as an external submission protocol.\n

## Contract API validation boundary

`WorkloadContract` is a Rust API, not a network-facing parser. Validation is bounded before graph traversal: at most 256 nodes, 65,536 directed links, 100,000 tasks, 1,000,000 dependency edges and 128-byte ASCII identifiers. The compiler preserves descriptor order and task IDs. Resource support and enabled-resource speed checks are delegated to the canonical `Cluster::validate` implementation after contract-specific graph checks.

There is no committed JSON or Protocol Buffers schema, parser, or wire-compatibility guarantee yet. Do not accept untrusted external workload payloads through this API until a parser with explicit byte/depth limits and malformed-input tests exists.
