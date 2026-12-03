# Project Status

**Phase:** 1 — formal model and simulator  
**Release:** No software release  
**Implementation status:** Deterministic simulator with multi-family workloads, CSV output, dependency-output transfers and shared directed-link reservations. Cost-aware placement policy added; CI validation is pending for this revision.

## Implemented
- Rust workspace and task/node/resource/link models.
- Dependency-aware discrete-event execution.
- Independent CPU/GPU slot accounting.
- FIFO, round-robin, capability-aware, locality-aware and cost-aware scheduling policies.
- Nine deterministic workload scenarios.
- External input transfer and task-produced intermediate data transfer.
- Same-direction link reservation and queue-wait accounting.
- JSON-lines-style output and CSV benchmark mode.
- Regression tests across workload families and policies.

## Current limitations
- Same-direction links are serialized in dispatch order; this is not a packet-level or fair-share bandwidth model.
- Opposite directions are independent; shared half-duplex media are not represented.
- Direct links only; no multi-hop routing.
- Intermediate outputs are modeled as copies, without caching, replication, eviction or memory accounting.
- Link reservations are not dynamically rescheduled after admission.
- Node speeds are normalized parameters, not measured hardware values.
- No failures, checkpointing, live membership, real worker runtime or GPU backend.

## Phase 1 exit criteria
1. Compile and pass deterministic simulator tests. **Previously passed; expanded model awaiting CI validation.**
2. Validate dependency-cycle and invalid-topology handling. **Covered by tests.**
3. Validate independent CPU/GPU slot accounting. **Covered by tests.**
4. Exercise multiple workload families and machine-readable output. **Implemented.**
5. Model dependency outputs and shared-link contention. **First-order reservation model implemented.**
6. Compare policies over repeatable parameter sweeps. **Not yet implemented.**
7. Calibrate simulation assumptions against measured hardware. **Not started.**

No current result is a physical hardware benchmark. Synthetic model outputs are not evidence of real-world speedup.
