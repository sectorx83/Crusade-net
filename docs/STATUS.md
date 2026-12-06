# Project Status

**Phase:** 1–2 transition — simulator validation and initial workload contract  
**Release:** No software release  
**Implementation status:** Deterministic simulator with nine workload families, five scheduling policies, dependency-output transfers, shared directed-link reservations, reproducible parameter sweeps, matched policy analysis and an import path for measured calibration profiles.

## Implemented
- Rust workspace and task/node/resource/link models.
- Dependency-aware discrete-event execution and CPU/GPU slot accounting.
- FIFO, round-robin, capability-aware, locality-aware and cost-aware scheduling policies.
- Nine deterministic workload scenarios.
- External input and intermediate dependency-output transfers.
- Same-direction link reservation and queue-wait accounting.
- Scenario CSV, parameter sweep CSV and matched policy-analysis CSV; analysis rejects duplicate policy rows and invalid makespans per configuration.
- 48 parameter configurations per scenario, 2,160 policy observations.
- Strict calibration CSV importer for measured CPU/GPU task times and directed-link throughput/latency.
- Calibration validation for invalid values, unknown targets and unsupported node resources.
- Calibrated reference-pipeline execution across all five policies.
- Initial bounded in-process v1 workload contract and deterministic compiler into the simulator's canonical model.
- Contract validation regression coverage for unsupported versions, identifiers, graph bounds, duplicate/missing references, cycles, resource support, invalid speeds, durations and directed-link parameters.

## Performance evidence
- Added a sourced external benchmark landscape for Ray Data, Daft, Dask, Spark and Slurm.
- Added separate graphs for matched Ray Data/Daft published workload times, Dask's documented scheduler-overhead guidance, and Crusade-net's internal synthetic reference simulation.
- Added a separate analytical single-PC versus multi-PC Crusade-net model, with compute-bound and communication-bound scaling graphs and CSV assumptions.
- The model is illustrative only; no cross-product universal speed ranking or real-hardware Crusade-net speedup is claimed.

## Current limitations
- Added a host-side CPU microbenchmark and directed TCP transfer probe that emit calibration-compatible rows; repeated-sample mean/median/stddev/p95 are reported separately.
- Calibration currently consumes one median timing per resource/node or directed link; no repeated-sample distribution is imported into the simulator.
- Calibration command targets the built-in reference pipeline node/link IDs.
- Benchmark methodology, workload representativeness and raw sample provenance must be managed externally.
- Same-direction links are serialized in dispatch order; not a packet-level or fair-share network model.
- Direct links only; no multi-hop routing, caching, memory pressure, failures, checkpointing or live membership.
- Node speed factors and synthetic sweeps remain model parameters, not physical measurements.
- No production coordinator, real worker runtime or GPU execution backend.

## Phase 1 exit criteria
1. Deterministic simulator tests and CI. **Passed after calibration and sweep-analysis validation changes (GitHub Actions run #52).**
2. Validate invalid topology and dependency cycles. **Covered by tests.**
3. Validate CPU/GPU resource accounting. **Covered by tests.**
4. Exercise workload families and machine-readable output. **Implemented.**
5. Model dependency outputs and shared-link contention. **First-order reservation model implemented.**
6. Compare policies over repeatable sweeps and matched summaries. **Implemented.**
7. Import measured hardware parameters. **Initial strict calibration profile path implemented; physical calibration experiments not yet performed.**

## Phase 2 progress
- **Implemented:** typed in-process v1 contract, bounded validation and deterministic compilation.
- **Pending:** external serialization format, schema/version compatibility policy, parser fixtures and malformed-input tests, plus parity tests for serialized and in-process compilation.
- No external workload submission protocol exists yet.

No current result is a physical hardware benchmark. Do not report a hardware speedup until calibrated measurements and validation against real execution are available.


## Latest validation
GitHub Actions run #63 completed successfully on the contract validation regression revision. The workflow passed workspace tests, host benchmark CLI smoke test, multi-workload CSV experiment and the parameter-sweep CSV row-count check.
