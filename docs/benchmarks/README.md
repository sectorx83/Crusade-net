# Benchmark Programme

## Purpose
Measure whether Crusade-net improves end-to-end execution. Processor utilization alone is insufficient.

## Baselines
Compare optimized single-machine CPU, single-machine GPU where appropriate, a relevant established distributed/task-graph baseline, Crusade-net policies and feature ablations.

## Metrics
End-to-end wall-clock time, throughput, speedup, parallel efficiency, scheduling overhead, CPU/GPU utilization, memory, accelerator memory, data transferred, network use, energy/cost where measurable, recovery time and output correctness.

Speedup is relative to a named baseline under documented conditions. Do not compare different input sizes or correctness requirements as equivalent.

## Workloads
Start with embarrassingly parallel parameter sweeps, tiled rendering and independent numerical tasks. Add tightly coupled workloads only after communication and synchronization costs can be measured.

## Reproducibility
Record hardware, OS, driver/runtime versions, source revision, inputs, configuration, warm-up policy, repetitions, raw measurements, summary statistics and correctness checks.

Report median and spread, not only the best run. Include failures and cases where Crusade-net is slower.
