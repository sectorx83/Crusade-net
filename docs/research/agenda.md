# Research Agenda

## Primary question
Can a workload-aware heterogeneous execution architecture improve end-to-end performance or resilience on selected workload classes after accounting for communication, scheduling and data-movement overhead?

## Falsifiable hypotheses
- H1: Capability-aware placement can outperform generic placement when tasks differ materially in CPU/GPU suitability.
- H2: Data-locality-aware placement can reduce completion time when transfer cost is significant and data reuse exists.
- H3: Adaptive scheduling can help under changing resource availability when telemetry is accurate and adaptation overhead is bounded.
- H4: Checkpointing or selective recomputation can reduce recovery cost for suitable long-running tasks.
- H5: A workload-aware planner can identify cases where distribution is not worthwhile and keep work local.

## Questions
What metadata enables safe decomposition? How should the cost model represent computation, transfer, queueing and uncertainty? When is GPU offload beneficial after transfer and launch costs? How can scheduling adapt without oscillation? Which tasks can be retried safely? What consistency model is sufficient? How can benchmarks remain reproducible? Which workloads do not benefit?

## Method
Define workload and correctness contract; select baseline; measure single-machine CPU and GPU where relevant; add a conventional distributed baseline; add one Crusade-net feature at a time; repeat controlled trials; publish configuration, raw data and analysis; record negative results.

## Success criteria
Success is workload-specific. A feature must show meaningful improvement in a declared metric without unacceptable correctness, reliability, security or operational regressions.
