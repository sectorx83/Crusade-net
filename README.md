# CRUSADE-NET

## GHOSTNET — Research Programme

**Working title:** General-purpose heterogeneous adaptive computing architecture  
**Status:** Research / pre-alpha specification  
**Repository:** `sectorx83/Crusade-net`

GHOSTNET investigates whether heterogeneous computing resources—CPUs, GPUs, memory systems and network-connected machines—can be coordinated by an adaptive execution architecture to accelerate suitable computational workloads.

The goal is not merely to distribute jobs across machines. The research focuses on workload representation, dependency-aware decomposition, hardware-aware placement, data locality, communication cost, runtime adaptation, recovery and result validation.

> **Status:** GHOSTNET is a proposed architecture. This repository currently contains research documentation and an engineering plan; it is not yet a working supercomputer and has no validated speedup or demonstrated novelty.

## Vision

Build a computational fabric that can:
1. represent workloads as explicit computational graphs;
2. identify operations that may safely execute concurrently;
3. map operations to compatible CPU, GPU or other execution backends;
4. account for data movement, memory limits and network latency;
5. adapt execution when resource conditions change;
6. recover interrupted work where the workload supports recovery; and
7. validate, combine and report results reproducibly.

Potential application areas include scientific simulation, rendering, engineering, data processing and selected AI workloads. GHOSTNET is general-purpose research, not primarily a gaming project.

## Core research hypothesis

A runtime that jointly optimizes dependency structure, hardware suitability, data locality, communication cost and changing resource availability may outperform simpler scheduling strategies on selected workload classes.

This is a hypothesis, not a performance claim. Amdahl's law, synchronization, communication, memory bandwidth, data transfer and task granularity impose real limits. Some programs will not benefit from distribution.

## Proposed architecture

- **Workload model:** typed task/dependency graph.
- **Planner:** analyzes dependencies, costs and parallel opportunities.
- **Heterogeneous runtime:** dispatches work to CPU and GPU backends.
- **Adaptive scheduler:** selects placements using resource and network state.
- **Data/memory fabric:** manages data movement, caching, ownership and consistency.
- **Coordinator:** tracks execution state and task dependencies.
- **Recovery and validation:** retries eligible work and validates outputs.
- **Observability:** exposes traces, metrics and reproducible benchmarks.
- **Web control plane:** desktop-first browser dashboard for experiments and monitoring.

The dashboard is the user-facing application. Actual computation requires backend machines or managed server-side workers; a website alone cannot create remote compute capacity.

## Repository map

- `docs/architecture/` — system boundaries and proposed design.
- `docs/research/` — hypotheses, related work and open questions.
- `docs/roadmap/` — staged development plan.
- `docs/benchmarks/` — baseline and measurement methodology.
- `simulator/`, `runtime/`, `compiler/`, `compute/`, `scheduler/`, `memory/`, `dashboard/` — planned implementation areas.

These are planned areas, not claims that implementation already exists.

## Development principles

1. Measure before optimizing.
2. Preserve correctness before pursuing speed.
3. Prefer established protocols over unnecessary reinvention.
4. Treat untrusted workloads and nodes as security boundaries.
5. Record assumptions, failed experiments and negative results.
6. Compare against strong baselines, not only one desktop PC.
7. Make no performance claim without reproducible evidence.

## Start reading

- [Project status](docs/STATUS.md)
- [Documentation index](docs/README.md)
- [Architecture overview](docs/architecture/overview.md)
- [Research agenda](docs/research/agenda.md)
- [Five-year roadmap](docs/roadmap/README.md)

## Licensing

Crusade-net is distributed under the **Crusade-net Community Research License (CRL-1.0)** in [LICENSE](LICENSE). This is a custom, restrictive source-available licence, not an OSI-approved open-source licence. It permits private, non-commercial research and experimentation under stated conditions. Commercial use, redistribution, and publication of modified versions require prior written permission from the applicable rights holder. Review the complete licence before using the project.

The licence is a project-use policy, not a patent filing or a statement that GHOSTNET is patented or patentable. Third-party files may carry separate terms.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Research proposals should include a falsifiable hypothesis, baseline, workload, measurement plan and limitations. Contributions are subject to the terms in [LICENSE](LICENSE).
