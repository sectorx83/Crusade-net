# Scheduler Design

## Objective
Select task placements and execution order to improve a declared objective under dependency, resource, data-locality, policy and correctness constraints.

## Inputs
Ready tasks, dependency graph, resource capabilities, queue depth, measured task timings, data locations, transfer estimates, network observations, memory constraints and placement policy.

## Baselines
Implement and measure:
1. FIFO.
2. Round-robin across eligible workers.
3. Capability-aware placement.
4. Data-locality-aware placement.
5. Cost-aware greedy placement.
6. Experimental adaptive policy.

## Objective function
Possible objectives include makespan, throughput, cost, energy, data transfer, tail latency and resilience. These can conflict. A deployment must declare its primary objective and constraints.

## Stability
Account for migration cost and avoid moving tasks repeatedly in response to noisy measurements. Hysteresis, confidence intervals and bounded rescheduling are candidates to evaluate.

## Evaluation
Measure scheduling computation time, makespan, idle time, queue delay, utilization, data movement, failures and correctness. Include workloads where adaptive scheduling performs worse.