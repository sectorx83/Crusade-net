# Project Status

**Phase:** 1 — formal model and simulator  
**Release:** No software release  
**Implementation status:** Deterministic simulator, multi-family workload suite and CSV output are implemented; CI validation is pending for this revision.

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
- Seven deterministic workload scenarios added: CPU-parallel, GPU-batch, dependency-chain, data-locality, mixed DAG, network-constrained and the original reference pipeline.
- CLI emits JSON records by default and CSV rows with `--format=csv`.
- Regression tests exercise every workload under every policy.
- GitHub Actions runs the full workspace test suite and CSV benchmark command.

## Known limitations
- Direct network links only; no multi-hop routing or shared-link bandwidth contention.
- Task input transfer is modeled, but dependency output sizes and intermediate-object placement are not.
- Node speeds are normalized simulation parameters, not measured hardware values.
- No memory contention, accelerator launch overhead, failures, checkpointing or live membership model.
- No real worker runtime or GPU backend.
- Workload scenarios are hand-authored synthetic cases, not traces from production applications.

## Phase 1 exit criteria
1. Compile and pass deterministic simulator tests. **Previously complete; expanded suite awaiting CI validation.**
2. Validate dependency-cycle and invalid-topology handling. **Initial coverage added.**
3. Separate CPU and GPU slot accounting in tests. **Complete.**
4. Add configurable scenarios and machine-readable benchmark output. **Expanded; parameter-file configuration remains future work.**
5. Compare all policies over repeatable workload families. **Implemented; analysis across broader parameter sweeps remains.**
6. Document model assumptions and review the architecture. **In progress.**

There are no measured real-hardware performance results. Numerical speedups from the simulator are synthetic estimates only.
