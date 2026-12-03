# Performance landscape and benchmark graphs

**Snapshot:** 3 December 2026  
**Purpose:** evidence-based comparison of relevant open-source systems and published performance measurements.  
**Rule:** only compare numbers when the workload and test conditions are meaningfully matched.

## Executive view

Crusade-net is currently a simulator and research prototype. It has no deployed worker runtime, no real CPU/GPU execution backend, and no measured physical cluster performance. Therefore there is no defensible real-world speedup prediction for Crusade-net yet.

This folder separates three evidence classes:

1. **Published product measurements:** results reported by the project that ran the benchmark. These remain tied to that benchmark's hardware, software versions and workload.
2. **Published scheduler guidance:** approximate overhead figures from project documentation. These are context, not universal constants.
3. **Crusade-net simulation:** deterministic output from our own simplified model. This is useful for debugging hypotheses, not a real hardware claim.

## Graph 1 — Ray Data vs Daft

![Ray Data and Daft published benchmark runtimes](graphs/ray-data-vs-daft.svg)

Ray's benchmark documentation reports average and standard deviation over four runs, after a warm-up. It compares Daft 0.6.2 (built on Ray) with Ray Data 2.50 across five data-processing workloads. Lower runtime is better. The chart preserves each workload as its own matched comparison; it does not claim these results represent every Ray or Daft workload.

| Workload | Daft 0.6.2 | Ray Data 2.50 |
|---|---:|---:|
| Image classification | 195.3 ± 2.5 s | 111.2 ± 1.2 s |
| Document embedding | 51.3 ± 1.3 s | 29.4 ± 0.8 s |
| Audio transcription | 510.5 ± 10.4 s | 312.6 ± 3.1 s |
| Video object detection | 735.3 ± 7.6 s | 623.0 ± 1.4 s |
| Large-scale image embedding | 752.75 ± 5.5 s | 105.81 ± 0.79 s |

Source: [Ray Data benchmark documentation](https://docs.ray.io/en/latest/data/benchmark.html). Workload details and cluster configurations are described by the source. The large-scale embedding benchmark uses a substantially larger, different cluster composition; do not treat the five rows as one uniform hardware test.

## Graph 2 — Dask scheduler overhead guidance

![Dask documented scheduler overhead estimates](graphs/dask-scheduler-overhead.svg)

Dask's documentation gives approximate overhead guidance of about 200 microseconds per task for its shared-memory threaded scheduler and about 1 millisecond per task/Future for the distributed scheduler. These refer to different scheduler modes and contexts. The graph is an illustration of the documented estimates, not a controlled comparison between two products or a guaranteed constant.

Sources:
- [Dask shared-memory scheduler performance](https://docs.dask.org/en/stable/shared.html)
- [Dask distributed efficiency guidance](https://distributed.dask.org/en/stable/efficiency.html)

The practical lesson is important for Crusade-net: very small tasks can lose their theoretical parallelism to scheduling and communication overhead. Task batching and task granularity must be benchmarked.

## Graph 3 — Crusade-net's current internal simulation

![Crusade-net synthetic reference pipeline makespan](graphs/crusade-net-simulation.svg)

This is the repository's six-task synthetic reference pipeline, not a real machine benchmark. It reports makespan of 462.800 ms for FIFO and round-robin, and 241.657 ms for capability-aware and locality-aware. The model-relative speedups (2.3552× and 4.5105×) use normalized reference task durations. These figures are not comparable with the Ray or Dask graphs above.

Source: [Phase One reference scenario report](../results/phase-one-reference-scenario.md), revision `96c7ed859e3a80c5b2a26187e32a001befd48453`.

## Systems and repositories

| System | Main role | Why it matters to this research |
|---|---|---|
| [Ray](https://github.com/ray-project/ray) | Distributed applications, tasks, actors, data and training | Strong reference for distributed task execution and heterogeneous workloads |
| [Dask](https://github.com/dask/dask) | Task-graph parallelism and distributed Python analytics | Useful reference for DAG scheduling, task granularity and diagnostics |
| [Apache Spark](https://github.com/apache/spark) | Distributed data processing and SQL | Useful reference for stage scheduling, shuffle costs and fair scheduling |
| [Slurm](https://github.com/SchedMD/slurm) | Cluster resource allocation and batch scheduling | Useful reference for resource allocation, backfill, heterogeneous jobs and scheduler telemetry |
| [Crusade-net](https://github.com/sectorx83/Crusade-net) | Research prototype for workload-aware heterogeneous scheduling | Current contribution is a simulator and experimental cost model; production execution is not implemented |

This is a functional landscape, not a ranking. These systems solve overlapping but non-identical problems. Slurm is a cluster resource manager; Spark is a data-processing engine; Ray and Dask provide distributed execution abstractions. Comparing their raw runtimes without a shared workload, hardware, data and tuning would be misleading.

Official architecture and scheduling references:
- [Ray Data benchmark suite](https://docs.ray.io/en/latest/data/benchmark.html)
- [Dask performance and diagnostics](https://distributed.dask.org/en/stable/diagnosing-performance.html)
- [Spark job scheduling](https://spark.apache.org/docs/latest/job-scheduling)
- [Slurm overview](https://slurm.schedmd.com/overview.html)
- [Slurm scheduling configuration](https://slurm.schedmd.com/sched_config.html)

## What "expected speed" means for Crusade-net

There is currently **no validated real-world expected speedup**. A simulator estimate is conditional on its inputs and omitted costs. A realistic runtime estimate needs at least:

`T_{total} = T_{compute} + T_{transfer} + T_{scheduler} + T_{serialization} + T_{startup} + T_{synchronization}`

This is a bookkeeping model; actual systems may overlap some phases. A future benchmark should report wall-clock makespan, throughput, scheduler overhead, bytes moved, transfer time, CPU/GPU utilization, energy where available, and run-to-run dispersion.

A defensible comparison protocol:

1. Choose the same workload graph, input data and output validation for every system.
2. Use the same machines, CPU/GPU allocation, network, storage and software versions where possible.
3. Include warm-ups and multiple measured repetitions; report mean, median, standard deviation and p95.
4. Measure end-to-end wall time, not just kernel time or scheduler time.
5. Include a single-node baseline and a strong tuned baseline for each system.
6. Publish raw results, commands, configuration, hardware inventory and commit hashes.
7. Report failures and regressions, not only the best run.

## Single-PC versus Crusade-net cluster model

The [single-PC/cluster comparison](single-pc-vs-cluster.md) shows an ordinary PC, the same PC with a hypothetical Crusade-net runtime, and multi-PC worker clusters. It includes compute-bound and communication-bound scaling graphs. **These are illustrative model outputs, not measured Crusade-net performance or a promise of speedup.** Installing a runtime on one PC does not create extra compute capacity; scaling requires real worker machines, and communication-heavy jobs may not benefit.

![Single PC versus Crusade-net on one PC](graphs/single-pc-vs-crusade-net.svg)

![Compute-bound cluster scaling](graphs/compute-bound-scaling.svg)

![Communication-bound cluster scaling](graphs/communication-bound-scaling.svg)

See the assumptions, equation, CSV and path to real validation in [single-pc-vs-cluster.md](single-pc-vs-cluster.md).

## Data files

- `published-benchmarks.csv` — matched Ray Data vs Daft published timings.
- `dask-overhead.csv` — Dask's documented approximate per-task overhead figures.
- `crusade-net-simulation.csv` — internal synthetic reference-pipeline results.
- `systems-landscape.csv` — system roles and comparison caveats.

All graph source data is stored in CSV so the figures can be regenerated and reviewed. No synthetic Crusade-net result is mixed into external product measurements.
