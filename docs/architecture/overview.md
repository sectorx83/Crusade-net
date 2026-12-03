# Architecture Overview

## Purpose
Define the proposed logical architecture. This is a design baseline, not a completed implementation specification.

## Goals
- Execute suitable workloads across heterogeneous CPU/GPU resources.
- Make dependencies, data movement and execution costs explicit.
- Preserve correctness across distributed execution.
- Adapt placement when resource conditions change.
- Recover eligible work after interruption.
- Expose reproducible metrics and traces.
- Separate the browser dashboard from the compute plane.

## Non-goals
Crusade-net does not promise automatic parallelization of every program, linear speedup with node count, replacement of operating systems, or computation from browser tabs alone. It will not run arbitrary untrusted code without isolation.

## Logical planes
**Control plane:** authentication, experiment configuration, resource registration, policy, scheduling and observability.  
**Execution plane:** backend workers, CPU/GPU adapters, task lifecycle, local queues and sandboxing.  
**Data plane:** input distribution, object transfer, caching, replication, version tracking and output collection.  
**Research plane:** simulator, workloads, baselines, traces, metrics and regression tests.

## Proposed components

| Component | Responsibility |
|---|---|
| API gateway | Authenticated control API |
| Coordinator | Experiment and task state |
| Graph planner | Dependency and candidate-plan analysis |
| Scheduler | Resource placement and queue policy |
| Worker service | Executes authorized tasks on backend hosts |
| CPU/GPU backends | Hardware-specific execution |
| Data manager | Object identity, location and transfer |
| Telemetry collector | Metrics, traces and health |
| Simulator | Virtual nodes, links and failures |
| Dashboard | Browser-based control and visualization |

## Workload lifecycle
`SUBMITTED → VALIDATED → PLANNED → READY → DISPATCHED → RUNNING → COMPLETED`

Other states include `FAILED`, `CANCELLED`, `RETRY_PENDING`, `CHECKPOINTED` and `BLOCKED`. Every transition must be defined and auditable.

## Execution
A task becomes eligible when its predecessors complete and required inputs are available. The planner identifies parallel regions and critical paths. The scheduler selects a resource using a cost model. The runtime dispatches through a compatible backend.

The model must account for serialization, transfer, queueing, launch and synchronization—not only processor throughput.

## Provisional technology choices
Rust for systems services; C++ and vendor-supported interfaces for selected hardware backends; CUDA/ROCm where supported; TypeScript/Next.js for the web control plane; PostgreSQL for metadata; QUIC or another measured transport; OpenTelemetry-compatible observability. These are candidates, not immutable requirements.

## Deployment boundary
The desktop-first web dashboard can be deployed separately. Persistent coordination, storage and compute workers require backend infrastructure. The website is not itself a source of remote CPU/GPU capacity.
