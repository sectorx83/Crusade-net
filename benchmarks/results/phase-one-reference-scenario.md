# Phase One — Reference Scenario Results

**Run date:** 3 December 2026  
**Revision:** `96c7ed859e3a80c5b2a26187e32a001befd48453`  
**Execution:** GitHub Actions, stable Rust toolchain  
**Scenario:** Six-task heterogeneous CPU/GPU pipeline

## Results

| Policy | Makespan (ms) | Model speedup | Aggregate utilization | Input transferred |
|---|---:|---:|---:|---:|
| FIFO | 462.800 | 2.3552× | 0.2332 | 12.0 MB |
| Round-robin | 462.800 | 2.3552× | 0.2332 | 12.0 MB |
| Capability-aware | 241.657 | 4.5105× | 0.2957 | 10.0 MB |
| Locality-aware | 241.657 | 4.5105× | 0.2957 | 10.0 MB |

All four policies completed all six tasks and made six scheduling decisions. The capability-aware and locality-aware policies selected placements that reduced the simulated makespan in this particular scenario.

## Interpretation

These numbers are outputs of a synthetic discrete-event model. They are **not** measurements from real CPUs, GPUs, network links or a deployed cluster. The speedup denominator is the sum of reference task durations at normalized speed 1.0.

The equality of FIFO and round-robin results shows that this scenario is not diverse enough to distinguish those policies. Capability-aware and locality-aware also tie here, so this run does not establish that either policy is generally better.

## Reproducibility

Run:

```bash
cargo run -p crusade-net-simulator
cargo test --workspace
```

The model assumptions and omissions are documented in [the simulator README](../../simulator/README.md). The next evaluation should add multiple workload shapes, asymmetric network links, different CPU/GPU ratios and parameter sweeps before drawing scheduling conclusions.
