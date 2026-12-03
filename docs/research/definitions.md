# Terminology

- **Workload:** Computational request with defined inputs, outputs and correctness conditions.
- **Task:** Unit of work scheduled and executed under a defined contract.
- **Task graph:** Graph representing operations and dependencies.
- **DAG:** Directed acyclic graph.
- **Worker:** Authorized backend service executing tasks on a host.
- **Resource:** CPU, GPU, memory, storage or other schedulable capability.
- **Backend:** Implementation executing a task on a specific processor/runtime.
- **Data locality:** Relationship between task placement and input-data location.
- **Makespan:** Time from workload start to completion of the final required task.
- **Speedup:** Baseline execution time divided by candidate execution time for equivalent work and correctness.
- **Parallel efficiency:** Speedup divided by processing-unit count where meaningful.
- **Checkpoint:** Validated saved execution state restorable under specified compatibility conditions.
- **Control plane:** Services authenticating, configuring, coordinating and observing the system.
- **Data plane:** Services and links transferring task data and results.