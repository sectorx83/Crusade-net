# Single-PC vs Crusade-net cluster model

**Illustrative analytical model only — not a benchmark, measurement, forecast, or claim about current Crusade-net capabilities.**

## Comparison

- **Ordinary PC:** one machine running locally, without distributed coordination.
- **Crusade-net on one PC:** the same machine with a hypothetical runtime/worker layer. Installing software does not add CPU cores, GPU units, memory bandwidth, or compute capacity.
- **Crusade-net across PCs:** a hypothetical coordinator plus 2, 4, or 8 equal-capacity worker PCs. This is a cluster, not a faster single PC.

Crusade-net does not yet implement the production coordinator, worker service, or real execution backends. The cluster rows describe the intended architecture under declared assumptions only.

## Assumptions

The ordinary PC's local execution time is normalized to **100 seconds** for each workload profile. This is a scale reference, not a measured computer.

| Parameter | Compute-bound DAG | Communication-bound DAG |
|---|---:|---:|
| 1-PC baseline | 100 s | 100 s |
| Hypothetical 1-PC runtime overhead | 1.5 s | 2.0 s |
| 2-worker parallel efficiency | 87.5% | 55% |
| 4-worker parallel efficiency | 78.4% | 32% |
| 8-worker parallel efficiency | 56% | 18% |
| Coordination/transfer overhead (2 / 4 / 8 PCs) | 2.7 / 5.1 / 9.9 s | 8 / 18 / 42 s |

Distributed cases use the analytical model:

    T_cluster = T_local / (N × E_N) + T_overhead

N is worker count, E_N is assumed parallel efficiency, and T_overhead represents scheduling, communication, serialization and synchronization costs. Efficiency and overhead values are scenario assumptions, not measurements from Crusade-net or claims about a typical LAN.

## Interpretation

- On one PC, a distributed runtime can add overhead without adding hardware capacity.
- A compute-heavy workload can benefit from multiple PCs when enough independent work exists and communication is relatively small.
- A communication-heavy workload can hit a scaling ceiling or become slower as more workers increase data movement and coordination.
- More PCs do not guarantee linear speedup. Task granularity, data locality, network bandwidth/latency and scheduler overhead determine the break-even point.

## Turning this into real evidence

A real comparison requires the same DAG and input data on a measured local PC baseline and on actual worker machines. Record CPU/GPU models, memory, OS, compiler, runtime commit, network topology, link throughput/latency, warm-ups, repeated end-to-end wall times, scheduler time, bytes moved, utilization, median, standard deviation and p95. Validate outputs identically. Only replace the illustrative CSV with results from actual runs after the runtime and workers exist.

Research context: [Task Bench](https://legion.stanford.edu/pdfs/taskbench2020.pdf) treats task graphs, task granularity and dependency communication as core dimensions of runtime evaluation. A 2024 heterogeneous-scheduler study also reports that communication phases can materially change CPU/GPU scheduling results ([Frontiers in High Performance Computing](https://www.frontiersin.org/journals/high-performance-computing/articles/10.3389/fhpcp.2024.1473102/full)).
