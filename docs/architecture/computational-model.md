# Computational Model

## Initial model
The first model is an explicit task graph, normally a directed acyclic graph (DAG). Nodes describe operations; edges describe dependencies. Iterative or streaming workloads require separately specified semantics.

Each task should declare:
- stable task identifier and operation version;
- input/output object references and schemas;
- predecessor dependencies;
- resource and memory requirements;
- estimated work and backend compatibility;
- retry/idempotency classification;
- timeout and cancellation semantics;
- validation method.

## Task states
Proposed states: `CREATED`, `VALIDATED`, `BLOCKED`, `READY`, `QUEUED`, `DISPATCHED`, `RUNNING`, `CHECKPOINTED`, `SUCCEEDED`, `FAILED`, `RETRY_WAIT`, `CANCELLED`.

## Parallelism
Tasks may run concurrently only when declared dependencies and data semantics permit it. A graph does not make unsafe shared-memory operations safe. Mutable state requires explicit synchronization or ownership.

## Cost model
A first-order estimate is:

`T_task ≈ T_queue + T_launch + T_compute + T_input_transfer + T_output_transfer + T_sync`

Total completion time is governed by critical paths and contention, not simply the sum or average of task durations.

The scheduler should model uncertainty. If computing a schedule costs more than the benefit it provides, that policy should be rejected.

## Correctness
Each workload must declare output semantics, deterministic expectations, numerical tolerances and validation rules. Exact and approximate results must not be silently treated as equivalent.