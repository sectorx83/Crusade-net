<div align="center">

<img src="docs/assets/crusade-net-hero.svg" alt="Crusade-net heterogeneous compute architecture illustration" width="100%"/>

# CRUSADE-NET

### A research project in workload-aware heterogeneous computing.

[![Rust](https://img.shields.io/badge/core-Rust-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Phase](https://img.shields.io/badge/phase-01--02%20%7C%20simulator%20%2B%20contract-0f766e?style=flat-square)](docs/STATUS.md)
[![CI](https://img.shields.io/github/actions/workflow/status/sectorx83/Crusade-net/rust.yml?branch=main&style=flat-square&label=CI)](https://github.com/sectorx83/Crusade-net/actions)
[![License](https://img.shields.io/badge/license-CRL--1.0-475569?style=flat-square)](LICENSE)

**[Architecture](docs/architecture/overview.md) · [Research agenda](docs/research/agenda.md) · [Roadmap](docs/roadmap/README.md) · [Performance landscape](benchmarks/landscape/README.md) · [Benchmark report](benchmarks/results/phase-one-reference-scenario.md)**

</div>

---

## The idea

Modern workloads increasingly span CPUs, GPUs, memory hierarchies and network-connected machines. Crusade-net investigates whether these resources can be coordinated through a runtime that understands **the work itself**—not just the machines waiting to execute it.

The research focus is the interaction between:

- **Task structure** — dependencies, parallel regions and critical paths.
- **Hardware capability** — CPU/GPU suitability and available execution slots.
- **Data locality** — where inputs live and what it costs to move them.
- **Network conditions** — bandwidth, latency and communication overhead.
- **Runtime state** — queue pressure, resource availability and failures.
- **Correctness** — deterministic contracts, validation and safe recovery.

The objective is not to distribute every job indiscriminately. A capable runtime must also recognize when keeping work local is faster.

> **Research status — Phase One.** Crusade-net currently has a Rust discrete-event simulator, baseline scheduling policies and automated tests. It is not yet a production distributed-computing runtime. No real-hardware speedup or architectural novelty has been demonstrated.

## Architecture at a glance

<img src="docs/assets/crusade-net-architecture.svg" alt="Crusade-net architecture showing browser control plane, backend coordination, CPU and GPU workers, data movement and observability" width="100%"/>

The design separates three operational concerns:

| Plane | Responsibility |
|---|---|
| **Control** | Browser dashboard, authentication, experiment configuration and monitoring |
| **Coordination** | Task state, graph planning, resource discovery and scheduling |
| **Execution + data** | Backend CPU/GPU workers, input movement, output collection and telemetry |

The web dashboard is a **control and monitoring interface**, not a compute engine. Actual execution requires backend hosts or managed worker infrastructure. Browser tabs do not magically contribute remote CPU/GPU capacity.

## How a workload should move through the system

<img src="docs/assets/task-lifecycle.svg" alt="Task lifecycle: validate, plan graph, schedule, execute and validate results" width="100%"/>

1. **Validate** the workload contract, resource requirements and dependencies.
2. **Plan** the task graph and identify legal concurrency.
3. **Schedule** ready tasks against hardware and data-location costs.
4. **Execute** through the appropriate CPU or accelerator backend.
5. **Validate** outputs before marking dependent work complete.

This is the intended production lifecycle. The current simulator implements only an initial subset of it. A strict calibration importer can apply measured CPU task times and directed-link throughput/latency to the built-in reference topology; it does not discover hardware or validate model accuracy automatically.

## What exists today

### Phase One — simulator

The Rust simulator models a synthetic cluster containing heterogeneous nodes, CPU/GPU execution slots, task dependencies and direct network links.

| Implemented capability | Current scope |
|---|---|
| Workload representation | Tasks, dependencies and resource requirements |
| Resource model | CPU/GPU slots and normalized speed factors |
| Network model | Direct-link latency, bandwidth, external inputs and dependency-output transfers |
| Scheduling baselines | FIFO, round-robin, capability-aware, locality-aware and cost-aware |
| Metrics | Makespan, model-relative speedup, efficiency, utilization and transferred bytes |
| Validation | Rust regression tests and GitHub Actions CI |

**Run locally**

```bash
cargo run -p crusade-net-simulator
cargo test --workspace
```

See the [simulator guide](simulator/README.md) for model assumptions and limitations. The [performance landscape](benchmarks/landscape/README.md) includes a clearly labeled single-PC versus multi-PC cluster model, with compute-bound and communication-bound scaling graphs. These are illustrative assumptions, not measured speedups. A local [host benchmark utility](benchmarks/host/README.md) now measures a repeatable CPU kernel and directed TCP transfers to begin collecting real calibration data.

### Initial synthetic result

The first six-task reference scenario produced the following simulated makespans:

| Policy | Makespan | Model-relative speedup |
|---|---:|---:|
| FIFO | 462.8 ms | 2.36× |
| Round-robin | 462.8 ms | 2.36× |
| Capability-aware | 241.7 ms | 4.51× |
| Locality-aware | 241.7 ms | 4.51× |

These are **simulator outputs, not measurements from physical hardware**. The baseline is the sum of normalized task reference durations. The result is specific to one small synthetic scenario; it does not prove general superiority of either policy. In particular, FIFO and round-robin tie here, as do capability-aware and locality-aware.

[Read the complete reference report →](benchmarks/results/phase-one-reference-scenario.md)

## Research direction

The central hypothesis is that a runtime jointly modeling dependency structure, hardware suitability, data locality, communication cost and changing resource availability may improve end-to-end performance on selected workload classes.

That hypothesis must survive comparison with strong baselines and careful experiments. Amdahl's law, task granularity, synchronization, memory bandwidth, serialization and network transfer can erase theoretical gains.

Key questions include:

- When is GPU offload beneficial after transfer and launch overhead?
- How should the scheduler estimate compute, queueing and communication cost?
- When does locality outweigh raw processor throughput?
- How can scheduling adapt without oscillation?
- Which tasks are safe to retry, checkpoint or recompute?
- Which workloads should remain on one machine?

See the [research agenda](docs/research/agenda.md) and [related-work map](docs/research/related-work.md).

## Roadmap

| Stage | Focus | Status |
|---|---|---|
| 00 | Research framing and repository foundations | Complete |
| 01 | Formal model, simulator, scheduling baselines and initial calibration path | In progress |
| 02 | Workload graph compiler, versioned contract and cost model | Initial in-process v1 contract/compiler implemented; external wire format pending |
| 03 | Coordinator and real CPU workers | Planned |
| 04 | Data plane, transport and recovery | Planned |
| 05 | GPU backend and heterogeneous execution | Planned |
| 06 | Browser dashboard, observability and deployment | Planned |
| 07 | Controlled multi-node evaluation | Planned |

Phase 02 has started with a bounded, typed in-process workload contract and deterministic compiler. External serialization and compatibility guarantees remain unfinished. The full roadmap is in [docs/roadmap](docs/roadmap/README.md).

## Repository map

```text
Crusade-net/
├── crates/       # Rust runtime components (planned)
├── simulator/    # Implemented discrete-event simulator
├── dashboard/    # Desktop-first browser control plane (planned)
├── protocols/    # Versioned task and resource contracts (planned)
├── benchmarks/   # Workloads, baselines and results
├── deploy/       # Deployment definitions (planned)
├── configs/      # Experiment and runtime configuration
├── scripts/      # Development and benchmark utilities
├── tests/        # Cross-component tests
└── docs/         # Architecture, research and roadmap
```

## Engineering principles

1. **Correctness before speed.** A fast incorrect result is a failed computation.
2. **Measure end-to-end.** Include scheduling, serialization, transfer and synchronization costs.
3. **Use real baselines.** Compare against optimized local execution and relevant established systems.
4. **Expose assumptions.** Hardware, network, workload and configuration must be recorded.
5. **Publish negative results.** If distribution makes a workload slower, report it.
6. **Secure the execution boundary.** Workers and submitted workloads require authentication, isolation and least privilege.

## Contributing and licensing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before proposing changes.

Crusade-net uses the **Crusade-net Community Research License (CRL-1.0)**. It is a custom, restrictive source-available licence—not an OSI-approved open-source licence. Private non-commercial research and experimentation are permitted under its conditions; commercial use, redistribution and publication of modified versions require prior written permission. Read [LICENSE](LICENSE) in full.

The licence is not a patent filing or a claim that the architecture is patented or patentable.

---

<div align="center">

**Crusade-net · Research first. Measure everything.**

<sub>Current implementation: simulator and tests. Production distributed execution remains future work.</sub>

</div>
