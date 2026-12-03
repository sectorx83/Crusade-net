use std::collections::HashMap;

use crate::model::{Cluster, ResourceKind, Task};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchedulingPolicy { Fifo, RoundRobin, CapabilityAware, LocalityAware, CostAware }

impl SchedulingPolicy {
    pub fn name(self) -> &'static str {
        match self {
            Self::Fifo => "fifo",
            Self::RoundRobin => "round-robin",
            Self::CapabilityAware => "capability-aware",
            Self::LocalityAware => "locality-aware",
            Self::CostAware => "cost-aware",
        }
    }
}

fn transfer_finish(
    cluster: &Cluster,
    source: &str,
    target: &str,
    bytes: u64,
    now: f64,
    link_available_at: &[f64],
) -> f64 {
    if bytes == 0 || source == target { return now; }
    let Some((idx, link)) = cluster.links.iter().enumerate().find(|(_, link)| link.from == source && link.to == target) else {
        return f64::INFINITY;
    };
    let start = now.max(link_available_at.get(idx).copied().unwrap_or(now));
    start + link.latency_ms + bytes as f64 / link.bandwidth_bytes_per_ms
}

fn estimated_placement_cost(
    cluster: &Cluster,
    task: &Task,
    node_idx: usize,
    slot: ResourceKind,
    completed_locations: &HashMap<usize, usize>,
    now: f64,
    link_available_at: &[f64],
) -> f64 {
    let node = &cluster.nodes[node_idx];
    let mut ready_at = now;
    if let Some(source) = task.input_node.as_deref() {
        ready_at = ready_at.max(transfer_finish(cluster, source, &node.id, task.input_bytes, now, link_available_at));
    }
    for dependency in &task.dependencies {
        let Some(producer) = cluster.tasks.iter().find(|t| t.id == *dependency) else { return f64::INFINITY; };
        if producer.output_bytes == 0 { continue; }
        let Some(source_idx) = completed_locations.get(dependency).copied() else { return f64::INFINITY; };
        let source = &cluster.nodes[source_idx].id;
        ready_at = ready_at.max(transfer_finish(cluster, source, &node.id, producer.output_bytes, now, link_available_at));
    }
    ready_at + task.duration_ms / node.speed_for(slot)
}

pub(crate) fn choose_node(
    cluster: &Cluster,
    task: &Task,
    available: &[(usize, ResourceKind)],
    policy: SchedulingPolicy,
    round_robin_cursor: &mut usize,
    completed_locations: &HashMap<usize, usize>,
    now: f64,
    link_available_at: &[f64],
) -> Option<(usize, ResourceKind)> {
    let candidates: Vec<(usize, ResourceKind)> = available.iter().copied()
        .filter(|(i, slot)| {
            (*slot == ResourceKind::Cpu && cluster.nodes[*i].cpu_slots > 0
                && (task.resource == ResourceKind::Cpu || task.resource == ResourceKind::Any))
            || (*slot == ResourceKind::Gpu && cluster.nodes[*i].gpu_slots > 0
                && (task.resource == ResourceKind::Gpu || task.resource == ResourceKind::Any))
        })
        .collect();
    if candidates.is_empty() { return None; }

    match policy {
        SchedulingPolicy::Fifo => candidates.first().copied(),
        SchedulingPolicy::RoundRobin => {
            let selected = candidates[*round_robin_cursor % candidates.len()];
            *round_robin_cursor = (*round_robin_cursor + 1) % candidates.len();
            Some(selected)
        }
        SchedulingPolicy::CapabilityAware => candidates.into_iter().max_by(|&(a, ak), &(b, bk)| {
            cluster.nodes[a].speed_for(ak).total_cmp(&cluster.nodes[b].speed_for(bk))
        }),
        SchedulingPolicy::LocalityAware => candidates.into_iter().min_by(|&(a, ak), &(b, bk)| {
            let cost = |idx: usize, slot: ResourceKind| {
                let node = &cluster.nodes[idx];
                let transfer = task.input_node.as_ref().filter(|src| src.as_str() != node.id.as_str())
                    .map(|src| cluster.links.iter().find(|l| l.from == *src && l.to == node.id)
                        .map(|l| l.latency_ms + task.input_bytes as f64 / l.bandwidth_bytes_per_ms)
                        .unwrap_or(f64::INFINITY))
                    .unwrap_or(0.0);
                transfer + task.duration_ms / node.speed_for(slot)
            };
            cost(a, ak).total_cmp(&cost(b, bk))
        }),
        SchedulingPolicy::CostAware => candidates.into_iter().min_by(|&(a, ak), &(b, bk)| {
            estimated_placement_cost(cluster, task, a, ak, completed_locations, now, link_available_at)
                .total_cmp(&estimated_placement_cost(cluster, task, b, bk, completed_locations, now, link_available_at))
        }),
    }
}

pub fn task_is_ready(task: &Task, completed: &[usize]) -> bool {
    task.dependencies.iter().all(|dep| completed.contains(dep))
}
