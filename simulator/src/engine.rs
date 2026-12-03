use std::collections::HashMap;

use crate::metrics::SimulationReport;
use crate::model::{Cluster, ResourceKind, Task};
use crate::scheduler::{choose_node, task_is_ready, SchedulingPolicy};

#[derive(Debug)]
pub enum SimulationError {
    InvalidModel(String),
    UnreachableInput { task_id: usize, from: String, to: String },
    Deadlock,
}
impl std::fmt::Display for SimulationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidModel(s) => write!(f, "invalid model: {s}"),
            Self::UnreachableInput { task_id, from, to } => write!(f, "task {task_id} cannot transfer data from {from} to {to}"),
            Self::Deadlock => write!(f, "simulation stalled: unresolved dependency cycle or unavailable resource"),
        }
    }
}
impl std::error::Error for SimulationError {}

#[derive(Clone)]
struct RunningTask {
    id: usize,
    node: usize,
    slot: ResourceKind,
    finish_at: f64,
}

pub fn simulate(cluster: &Cluster, policy: SchedulingPolicy) -> Result<SimulationReport, SimulationError> {
    cluster.validate().map_err(SimulationError::InvalidModel)?;
    let mut completed: Vec<usize> = Vec::new();
    let mut completed_locations: HashMap<usize, usize> = HashMap::new();
    let mut running: Vec<RunningTask> = Vec::new();
    let mut compute_busy_by_node = vec![0.0; cluster.nodes.len()];
    // A link is a single-capacity server: transfers reserve it in FIFO dispatch
    // order, so concurrent requests queue instead of receiving free bandwidth.
    let mut link_available_at = vec![0.0_f64; cluster.links.len()];
    let mut now = 0.0_f64;
    let mut transfer_service_total = 0.0;
    let mut network_queue_wait_total = 0.0;
    let mut bytes_total = 0_u64;
    let mut decisions = 0_usize;
    let mut cursor = 0_usize;
    let sequential: f64 = cluster.tasks.iter().map(|t| t.duration_ms).sum();
    let mut remaining: Vec<&Task> = cluster.tasks.iter().collect();

    while completed.len() < cluster.tasks.len() {
        let mut available: Vec<(usize, ResourceKind)> = Vec::new();
        for (idx, node) in cluster.nodes.iter().enumerate() {
            let used_cpu = running.iter().filter(|r| r.node == idx && r.slot == ResourceKind::Cpu).count();
            let used_gpu = running.iter().filter(|r| r.node == idx && r.slot == ResourceKind::Gpu).count();
            for _ in used_cpu..node.cpu_slots { available.push((idx, ResourceKind::Cpu)); }
            for _ in used_gpu..node.gpu_slots { available.push((idx, ResourceKind::Gpu)); }
        }

        let mut i = 0;
        while i < remaining.len() {
            let task = remaining[i];
            if !task_is_ready(task, &completed) { i += 1; continue; }
            if let Some((node_idx, slot)) = choose_node(cluster, task, &available, policy, &mut cursor, &completed_locations, now, &link_available_at) {
                let target = &cluster.nodes[node_idx].id;
                let mut required_by_link: HashMap<usize, u64> = HashMap::new();

                let mut add_transfer = |source: &str, bytes: u64| -> Result<(), SimulationError> {
                    if bytes == 0 || source == target { return Ok(()); }
                    let link_idx = cluster.links.iter().position(|l| l.from == source && l.to == *target)
                        .ok_or_else(|| SimulationError::UnreachableInput {
                            task_id: task.id, from: source.to_owned(), to: target.clone()
                        })?;
                    *required_by_link.entry(link_idx).or_insert(0) += bytes;
                    Ok(())
                };

                if let Some(source) = task.input_node.as_deref() {
                    add_transfer(source, task.input_bytes)?;
                }
                for dependency in &task.dependencies {
                    let producer = cluster.tasks.iter().find(|t| t.id == *dependency).expect("validated dependency");
                    if producer.output_bytes > 0 {
                        let source_idx = *completed_locations.get(dependency).expect("ready dependency has completed location");
                        add_transfer(&cluster.nodes[source_idx].id, producer.output_bytes)?;
                    }
                }

                let mut data_ready_at = now;
                for (link_idx, bytes) in required_by_link {
                    let link = &cluster.links[link_idx];
                    let transfer_start = now.max(link_available_at[link_idx]);
                    let queue_wait = transfer_start - now;
                    let service_ms = link.latency_ms + bytes as f64 / link.bandwidth_bytes_per_ms;
                    let transfer_finish = transfer_start + service_ms;
                    link_available_at[link_idx] = transfer_finish;
                    data_ready_at = data_ready_at.max(transfer_finish);
                    network_queue_wait_total += queue_wait;
                    transfer_service_total += service_ms;
                    bytes_total += bytes;
                }

                let compute_ms = task.duration_ms / cluster.nodes[node_idx].speed_for(slot);
                let finish_at = data_ready_at + compute_ms;
                running.push(RunningTask { id: task.id, node: node_idx, slot, finish_at });
                compute_busy_by_node[node_idx] += compute_ms;
                decisions += 1;
                remaining.remove(i);
                let position = available.iter().position(|x| *x == (node_idx, slot)).unwrap();
                available.remove(position);
            } else { i += 1; }
        }

        if running.is_empty() && !remaining.is_empty() { return Err(SimulationError::Deadlock); }
        if !running.is_empty() {
            let next = running.iter().map(|r| r.finish_at).fold(f64::INFINITY, f64::min);
            now = next;
            let mut finished = Vec::new();
            running.retain(|r| {
                if (r.finish_at - next).abs() < 1e-9 { finished.push((r.id, r.node)); false } else { true }
            });
            for (id, node) in finished {
                completed.push(id);
                completed_locations.insert(id, node);
            }
        }
    }

    let total_slots: usize = cluster.nodes.iter().map(|n| n.cpu_slots + n.gpu_slots).sum();
    let total_busy: f64 = compute_busy_by_node.iter().sum();
    let speedup = if now > 0.0 { sequential / now } else { 0.0 };
    let efficiency = if total_slots > 0 { speedup / total_slots as f64 } else { 0.0 };
    let utilization = if now > 0.0 && total_slots > 0 { total_busy / (now * total_slots as f64) } else { 0.0 };
    Ok(SimulationReport {
        policy: policy.name().into(), makespan_ms: now, sequential_baseline_ms: sequential,
        speedup, efficiency, aggregate_utilization: utilization.min(1.0),
        transferred_bytes: bytes_total, transfer_time_ms: transfer_service_total,
        network_queue_wait_ms: network_queue_wait_total,
        completed_tasks: completed.len(), scheduling_decisions: decisions,
    })
}
