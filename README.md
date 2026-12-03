# CRUSADE-NET

**Status:** Phase One — formal model and simulator implementation  
**Repository:** `sectorx83/Crusade-net`

Crusade-net is a research and engineering project investigating whether heterogeneous computing resources—CPUs, GPUs, memory systems and network-connected machines—can be coordinated by an adaptive execution architecture to accelerate suitable computational workloads.

The goal is not merely to distribute jobs across machines. The work focuses on workload representation, dependency-aware decomposition, hardware-aware placement, data locality, communication cost, runtime adaptation, recovery and result validation.

> **Current status:** The repository now contains the first Rust discrete-event simulator implementation and tests. It is an experimental model, not a working supercomputer. No real hardware speedup or architectural novelty has been demonstrated.

## Research objective

Build a computational fabric that can:
1. represent workloads as explicit computational graphs;
2. identify operations that may safely execute concurrently;
3. map operations to compatible CPU/GPU execution resources;
4. account for data movement, memory limits and network latency;
5. adapt execution when resource conditions change;
6. recover interrupted work where the workload supports recovery; and
7. validate, combine and report results reproducibly.

Potential application areas include scientific simulation, rendering, engineering and data processing. Some workloads will not benefit from distribution.

## Core research hypothesis

A runtime that jointly considers dependency structure, hardware suitability, data locality, communication cost and changing resource availability may outperform simpler scheduling strategies on selected workload classes.

This is a hypothesis, not a performance claim. Amdahl's law, synchronization, communication, memory bandwidth, data transfer and task granularity impose real limits.

## Architecture

- **Workload model:** typed task/dependency graph.
- **Planner:** analyzes dependencies, costs and parallel opportunities.
- **Heterogeneous runtime:** dispatches work to CPU and GPU backends.
- **Adaptive scheduler:** selects placements using resource and network state.
- **Data/memory fabric:** manages data movement, caching, ownership and consistency.
- **Coordinator:** tracks execution state and task dependencies.
- **Recovery and validation:** retries eligible work and validates outputs.
- **Observability:** exposes traces, metrics and reproducible benchmarks.
- **Web control plane:** desktop-first browser dashboard for experiments and monitoring.

The dashboard is only the control and monitoring interface. Actual computation requires backend machines or managed server-side workers; a website alone cannot create remote compute capacity.

## Phase One: formal model and simulator

The first implementation is a Rust discrete-event simulator. It currently models:
- task dependencies and readiness;
- heterogeneous CPU/GPU slots and normalized execution rates;
- input-data location and direct-link transfer costs;
- FIFO, round-robin, capability-aware and locality-aware policies;
- makespan, baseline speedup, efficiency, utilization and transfer metrics.

Run it with:

```bash
cargo run -p crusade-net-simulator
cargo test -p crusade-net-simulator
```

The simulator's assumptions and limitations are documented in [simulator/README.md](simulator/README.md). Simulated speedups are not hardware benchmark results.

## Repository map

- `crates/` — planned Rust runtime components.
- `simulator/` — executable simulation and tests.
- `dashboard/` — browser-based control plane.
- `protocols/` — versioned task/resource contracts.
- `benchmarks/` — workloads, baselines and result methodology.
- `docs/` — architecture, research and roadmap.

## Development principles

1. Measure before optimizing.
2. Preserve correctness before pursuing speed.
3. Compare against strong, relevant baselines.
4. Treat untrusted workloads and nodes as security boundaries.
5. Record assumptions, failed experiments and negative results.
6. Make no performance claim without reproducible evidence.

## Licensing

Crusade-net is distributed under the **Crusade-net Community Research License (CRL-1.0)** in [LICENSE](LICENSE). This is a custom, restrictive source-available licence, not an OSI-approved open-source licence. It permits private, non-commercial research and experimentation under stated conditions. Commercial use, redistribution and publication of modified versions require prior written permission. Review the complete licence before using the project.

The licence is a project-use policy, not a patent filing or a statement that the architecture is patented or patentable. Third-party files may carry separate terms.

See [CONTRIBUTING.md](CONTRIBUTING.md) before proposing changes.
