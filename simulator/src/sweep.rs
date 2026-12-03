//! Reproducible Cartesian parameter sweeps over workload and cluster conditions.
use std::collections::HashMap;

use crate::model::{Cluster, Task};
use crate::scenarios::workload_suite;
use crate::{simulate, SimulationReport, SchedulingPolicy};

pub const BANDWIDTH_FACTORS: &[f64] = &[0.5, 1.0, 2.0];
pub const LATENCY_FACTORS: &[f64] = &[0.5, 1.0];
pub const CPU_SPEED_FACTORS: &[f64] = &[0.75, 1.25];
pub const GPU_SPEED_FACTORS: &[f64] = &[0.75, 1.25];
pub const TASK_REPLICAS: &[usize] = &[1, 2];

pub const POLICIES: &[SchedulingPolicy] = &[
    SchedulingPolicy::Fifo,
    SchedulingPolicy::RoundRobin,
    SchedulingPolicy::CapabilityAware,
    SchedulingPolicy::LocalityAware,
    SchedulingPolicy::CostAware,
];

#[derive(Clone, Debug)]
pub struct SweepRecord {
    pub scenario: String,
    pub bandwidth_factor: f64,
    pub latency_factor: f64,
    pub cpu_speed_factor: f64,
    pub gpu_speed_factor: f64,
    pub task_replicas: usize,
    pub report: SimulationReport,
}

/// Runs the complete, deterministic 48-point cluster/workload matrix for every
/// scenario and scheduling policy (currently 2,160 simulation observations).
pub fn run_parameter_sweep() -> Result<Vec<SweepRecord>, String> {
    let mut records = Vec::new();
    for (scenario_name, base) in workload_suite() {
        for &bandwidth_factor in BANDWIDTH_FACTORS {
            for &latency_factor in LATENCY_FACTORS {
                for &cpu_speed_factor in CPU_SPEED_FACTORS {
                    for &gpu_speed_factor in GPU_SPEED_FACTORS {
                        for &task_replicas in TASK_REPLICAS {
                            let cluster = transform_cluster(
                                &base, bandwidth_factor, latency_factor,
                                cpu_speed_factor, gpu_speed_factor, task_replicas,
                            );
                            cluster.validate().map_err(|e| format!("{scenario_name}: {e}"))?;
                            for &policy in POLICIES {
                                let report = simulate(&cluster, policy)
                                    .map_err(|e| format!("{scenario_name} / {}: {e}", policy.name()))?;
                                records.push(SweepRecord {
                                    scenario: scenario_name.to_owned(),
                                    bandwidth_factor, latency_factor, cpu_speed_factor,
                                    gpu_speed_factor, task_replicas, report,
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(records)
}

fn transform_cluster(
    base: &Cluster,
    bandwidth_factor: f64,
    latency_factor: f64,
    cpu_speed_factor: f64,
    gpu_speed_factor: f64,
    task_replicas: usize,
) -> Cluster {
    let mut cluster = base.clone();
    for node in &mut cluster.nodes {
        node.cpu_speed *= cpu_speed_factor;
        node.gpu_speed *= gpu_speed_factor;
    }
    for link in &mut cluster.links {
        link.bandwidth_bytes_per_ms *= bandwidth_factor;
        link.latency_ms *= latency_factor;
    }

    if task_replicas > 1 {
        let original = cluster.tasks.clone();
        let stride = original.iter().map(|task| task.id).max().unwrap_or(0) + 1;
        let mut expanded = Vec::with_capacity(original.len() * task_replicas);
        for replica in 0..task_replicas {
            let offset = stride * replica;
            let mut ids = HashMap::with_capacity(original.len());
            for task in &original {
                ids.insert(task.id, task.id + offset);
            }
            for task in &original {
                let mut copy: Task = task.clone();
                copy.id = ids[&task.id];
                copy.dependencies = task.dependencies.iter().map(|id| ids[id]).collect();
                expanded.push(copy);
            }
        }
        cluster.tasks = expanded;
    }
    cluster
}

impl SweepRecord {
    pub fn csv_header() -> &'static str {
        "scenario,bandwidth_factor,latency_factor,cpu_speed_factor,gpu_speed_factor,task_replicas,policy,makespan_ms,sequential_baseline_ms,speedup,efficiency,aggregate_utilization,transferred_bytes,transfer_time_ms,network_queue_wait_ms,completed_tasks,scheduling_decisions"
    }

    pub fn to_csv(&self) -> String {
        let r = &self.report;
        format!(
            "{},{:.2},{:.2},{:.2},{:.2},{},{},{:.3},{:.3},{:.4},{:.4},{:.4},{},{:.3},{:.3},{},{}",
            self.scenario, self.bandwidth_factor, self.latency_factor,
            self.cpu_speed_factor, self.gpu_speed_factor, self.task_replicas,
            r.policy, r.makespan_ms, r.sequential_baseline_ms, r.speedup,
            r.efficiency, r.aggregate_utilization, r.transferred_bytes,
            r.transfer_time_ms, r.network_queue_wait_ms, r.completed_tasks,
            r.scheduling_decisions,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replica_expansion_preserves_dependency_graph_per_copy() {
        let base = crate::scenarios::heterogeneous_pipeline();
        let expanded = transform_cluster(&base, 1.0, 1.0, 1.0, 1.0, 2);
        assert_eq!(expanded.tasks.len(), base.tasks.len() * 2);
        expanded.validate().unwrap();
        let second = expanded.tasks.iter().filter(|task| task.id >= 6).count();
        assert_eq!(second, base.tasks.len());
        assert_eq!(expanded.tasks.iter().find(|task| task.id == 9).unwrap().dependencies, vec![6, 7]);
    }

    #[test]
    fn parameter_sweep_is_complete_and_repeatable() {
        let first = run_parameter_sweep().unwrap();
        assert_eq!(first.len(), 9 * 3 * 2 * 2 * 2 * 2 * POLICIES.len());
        let second = run_parameter_sweep().unwrap();
        assert_eq!(first.iter().map(SweepRecord::to_csv).collect::<Vec<_>>(),
                   second.iter().map(SweepRecord::to_csv).collect::<Vec<_>>());
    }
}
