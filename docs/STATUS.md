# Project Status

**Phase:** 1 — formal model and simulator  
**Release:** No software release  
**Implementation status:** Deterministic simulator with nine workload families, five scheduling policies, dependency-output transfers, shared directed-link reservations, cost-aware placement estimates aligned with link reservations, and a reproducible parameter-sweep runner.

## Implemented
- Rust workspace and task/node/resource/link models.
- Dependency-aware discrete-event execution.
- Independent CPU/GPU slot accounting.
- FIFO, round-robin, capability-aware, locality-aware and cost-aware scheduling policies.
- Nine deterministic workload scenarios.
- External input transfer and task-produced intermediate data transfer.
- Same-direction link reservation and queue-wait accounting.
- Standard scenario CSV mode.
- Parameter sweep across bandwidth, latency, CPU/GPU speed and task-graph replication: 48 configurations per scenario, 2,160 policy observations.
- Stable sweep CSV schema with workload parameters and execution metrics.
- Regression tests for dependency-preserving graph replication, deterministic sweep output and aggregated same-link transfer cost estimates.

## Current limitations
- Same-direction links are serialized in dispatch order; this is not a packet-level or fair-share bandwidth model.
- Opposite directions are independent; shared half-duplex media are not represented.
- Direct links only; no multi-hop routing.
- Intermediate outputs are modeled as copies, without caching, replication, eviction or memory accounting.
- Link reservations are not dynamically rescheduled after admission.
- Node speeds are normalized parameters, not measured hardware values.
- Parameter sweep varies the current synthetic model; it does not calibrate it against hardware.
- No failures, checkpointing, live membership, real worker runtime or GPU backend.

## Phase 1 exit criteria
1. Compile and pass deterministic simulator tests. **Passed in GitHub Actions after cost-estimate alignment.**
2. Validate dependency-cycle and invalid-topology handling. **Covered by tests.**
3. Validate independent CPU/GPU slot accounting. **Covered by tests.**
4. Exercise multiple workload families and machine-readable output. **Implemented.**
5. Model dependency outputs and shared-link contention. **First-order reservation model implemented.**
6. Compare policies over repeatable parameter sweeps. **Implemented; CI runs the sweep CLI and verifies all 2,160 observations plus its header.**
7. Calibrate simulation assumptions against measured hardware. **Not started.**

No current result is a physical hardware benchmark. Synthetic model outputs are not evidence of real-world speedup.
