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
    // The simulator combines all bytes for a task on a directed link into one
    // reservation. Mirror that rule here so the cost model does not treat
    // simultaneous inputs as independent transfers that overlap for free.
    let mut bytes_by_link: HashMap<usize, u64> = HashMap::new();
    let mut add_transfer = |source: &str, bytes: u64| -> bool {
        if bytes == 0 || source == node.id { return true; }
        let Some(link_idx) = cluster.links.iter().position(|link| link.from == source && link.to == node.id) else {
            return false;
        };
        *bytes_by_link.entry(link_idx).or_insert(0) += bytes;
        true
    };

    if let Some(source) = task.input_node.as_deref() {
        if !add_transfer(source, task.input_bytes) { return f64::INFINITY; }
    }
    for dependency in &task.dependencies {
        let Some(producer) = cluster.tasks.iter().find(|candidate| candidate.id == *dependency) else {
            return f64::INFINITY;
        };
        if producer.output_bytes == 0 { continue; }
        let Some(source_idx) = completed_locations.get(dependency).copied() else {
            return f64::INFINITY;
        };
        if !add_transfer(&cluster.nodes[source_idx].id, producer.output_bytes) {
            return f64::INFINITY;
        }
    }

    let mut ready_at = now;
    for (link_idx, bytes) in bytes_by_link {
        let link = &cluster.links[link_idx];
        let available_at = link_available_at.get(link_idx).copied().unwrap_or(now);
        let transfer_start = now.max(available_at);
        let transfer_finish = transfer_start + link.latency_ms
            + bytes as f64 / link.bandwidth_bytes_per_ms;
        ready_at = ready_at.max(transfer_finish);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Link, Node};

    #[test]
    fn cost_estimate_aggregates_inputs_on_the_same_directed_link() {
        let cluster = Cluster {
            nodes: vec![
                Node { id: "source".into(), cpu_slots: 1, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 0 },
                Node { id: "target".into(), cpu_slots: 1, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 0 },
            ],
            links: vec![Link { from: "source".into(), to: "target".into(), bandwidth_bytes_per_ms: 100.0, latency_ms: 5.0 }],
            tasks: vec![
                Task { id: 1, duration_ms: 1.0, resource: ResourceKind::Cpu, dependencies: vec![], input_bytes: 0, input_node: None, output_bytes: 200 },
                Task { id: 2, duration_ms: 1.0, resource: ResourceKind::Cpu, dependencies: vec![], input_bytes: 0, input_node: None, output_bytes: 300 },
                Task { id: 3, duration_ms: 10.0, resource: ResourceKind::Cpu, dependencies: vec![1, 2], input_bytes: 100, input_node: Some("source".into()), output_bytes: 0 },
            ],
        };
        let locations = HashMap::from([(1, 0), (2, 0)]);
        let estimate = estimated_placement_cost(
            &cluster, &cluster.tasks[2], 1, ResourceKind::Cpu, &locations, 10.0, &[0.0],
        );

        // One reservation: 5 ms latency + 600 / 100 bytes per ms, then 10 ms compute.
        assert!((estimate - 31.0).abs() < 1e-9);
    }
}
