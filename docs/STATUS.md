# Project Status

**Phase:** 1 — formal model and simulator  
**Release:** No software release  
**Implementation status:** Initial simulator source and test suite added; local compilation and test execution still required.

## Phase 0 completed
- Repository identity established as Crusade-net.
- Initial architecture, research and roadmap documents drafted.
- Restrictive Crusade-net Community Research License (CRL-1.0) adopted.

## Phase 1 implementation started
- Rust workspace initialized.
- Task, resource, node and network-link models implemented.
- Dependency-aware discrete-event execution engine added.
- CPU/GPU resource-slot accounting added.
- FIFO, round-robin, capability-aware and locality-aware baseline policies added.
- Synthetic heterogeneous pipeline scenario added.
- JSON metrics report and initial automated tests added.

## Known limitations
- Direct network links only; no multi-hop routing.
- Task input transfer is modeled, but dependency output sizes and intermediate-object placement are not.
- Node speeds are normalized simulation parameters, not measured hardware values.
- No memory contention, accelerator launch overhead, failures, checkpointing or live membership model.
- No real worker runtime or GPU backend.
- Source has not yet been verified by a successful local Cargo build/test run.

## Phase 1 exit criteria
1. Compile and pass deterministic simulator tests.
2. Validate dependency-cycle and invalid-topology handling.
3. Separate CPU and GPU slot accounting in tests.
4. Add configurable scenarios and machine-readable benchmark output.
5. Compare all policies over repeatable workload families.
6. Document model assumptions and review the architecture.

There are no measured real-hardware performance results. Numerical speedups from the simulator are synthetic estimates only.
