# Five-Year Research Roadmap

This is an ambitious planning horizon, not a delivery guarantee. Milestones depend on hardware, contributors, funding and experimental results.

## Year 1 — Formal model and simulator
Define task schema, dependency model, lifecycle and resource descriptors. Build a discrete-event simulator for heterogeneous nodes and network links. Implement FIFO, round-robin and capability-aware baselines. Add synthetic workloads, traces, benchmark reports and threat model.

**Exit gate:** reproducible simulator results and reviewed architecture specification.

## Year 2 — Runtime foundation
Implement coordinator, worker service and CPU reference backend. Add dispatch, state tracking, observability, data objects and failure tests.

**Exit gate:** correct execution of real CPU workloads across a small controlled set of backend machines.

## Year 3 — Heterogeneous execution
Integrate one GPU backend. Define compatibility interfaces. Measure CPU/GPU crossover points and transfer overhead. Compare against established runtimes.

**Exit gate:** reproducible CPU/GPU execution with correctness and performance reports.

## Year 4 — Adaptation and resilience
Evaluate adaptive scheduling, checkpoint/recovery for supported tasks, data locality and bounded replanning. Add multi-tenant isolation and security review.

**Exit gate:** measured benefit on clearly identified workload classes with documented limitations.

## Year 5 — Hardening and independent evaluation
Stabilize APIs/protocols, conduct external security and architecture review, run larger benchmarks, publish reproducibility artifacts and decide whether evidence supports a distinct contribution.

**Exit gate:** independently repeatable results and stable documentation.

At every stage, stop or redesign features that fail correctness, security, reproducibility or cost-benefit tests.