# Project Status

**Phase:** 1 — formal model and simulator  
**Release:** No software release  
**Implementation status:** Initial simulator compiles and passes its automated test suite in GitHub Actions.

## Phase 0 completed
- Repository identity established as Crusade-net.
- Initial architecture, research and roadmap documents drafted.
- Crusade-net Community Research License (CRL-1.0) adopted.

## Phase 1 implementation
- Rust workspace initialized.
- Task, resource, node and network-link models implemented.
- Dependency-aware discrete-event execution engine added.
- CPU/GPU resource-slot accounting added.
- FIFO, round-robin, capability-aware and locality-aware baseline policies added.
- Synthetic heterogeneous pipeline scenario added.
- JSON metrics report and six automated tests added.
- GitHub Actions workflow added; first run passed on 3 December 2026.
- Reference experiment output recorded in `benchmarks/results/phase-one-reference-scenario.md`.

## Known limitations
- Direct network links only; no multi-hop routing.
- Task input transfer is modeled, but dependency output sizes and intermediate-object placement are not.
- Node speeds are normalized simulation parameters, not measured hardware values.
- No memory contention, accelerator launch overhead, failures, checkpointing or live membership model.
- No real worker runtime or GPU backend.
- FIFO and round-robin produce the same result on the current small reference scenario; broader workloads are needed to distinguish policies.

## Phase 1 exit criteria
1. Compile and pass deterministic simulator tests. **Complete.**
2. Validate dependency-cycle and invalid-topology handling. **Initial coverage added.**
3. Separate CPU and GPU slot accounting in tests. **Complete.**
4. Add configurable scenarios and machine-readable benchmark output. **Partially complete.**
5. Compare all policies over repeatable workload families. **In progress.**
6. Document model assumptions and review the architecture. **In progress.**

There are no measured real-hardware performance results. Numerical speedups from the simulator are synthetic estimates only.
