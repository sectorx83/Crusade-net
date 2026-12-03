use crate::model::{Cluster, ResourceKind, Task};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchedulingPolicy { Fifo, RoundRobin, CapabilityAware, LocalityAware }

impl SchedulingPolicy {
    pub fn name(self) -> &'static str {
        match self {
            Self::Fifo => "fifo",
            Self::RoundRobin => "round-robin",
            Self::CapabilityAware => "capability-aware",
            Self::LocalityAware => "locality-aware",
        }
    }
}

pub(crate) fn choose_node(
    cluster: &Cluster,
    task: &Task,
    available: &[(usize, ResourceKind)],
    policy: SchedulingPolicy,
    round_robin_cursor: &mut usize,
) -> Option<(usize, ResourceKind)> {
    let candidates: Vec<(usize, ResourceKind)> = available.iter().copied()
        .filter(|(i, slot)| {
            *slot == ResourceKind::Cpu && cluster.nodes[*i].cpu_slots > 0
                && (task.resource == ResourceKind::Cpu || task.resource == ResourceKind::Any)
            || *slot == ResourceKind::Gpu && cluster.nodes[*i].gpu_slots > 0
                && (task.resource == ResourceKind::Gpu || task.resource == ResourceKind::Any)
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
            cluster.nodes[a].speed_for(ak)
                .partial_cmp(&cluster.nodes[b].speed_for(bk)).unwrap()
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
            cost(a, ak).partial_cmp(&cost(b, bk)).unwrap()
        }),
    }
}

pub fn task_is_ready(task: &Task, completed: &[usize]) -> bool {
    task.dependencies.iter().all(|dep| completed.contains(dep))
}
