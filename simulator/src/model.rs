use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceKind { Cpu, Gpu, Any }

#[derive(Clone, Debug)]
pub struct Task {
    pub id: usize,
    pub duration_ms: f64,
    pub resource: ResourceKind,
    pub dependencies: Vec<usize>,
    pub input_bytes: u64,
    pub input_node: Option<String>,
    /// Output produced on the node where this task executes. Each dependent task
    /// receives a copy when it executes on a different node.
    pub output_bytes: u64,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub id: String,
    pub cpu_slots: usize,
    pub gpu_slots: usize,
    pub cpu_speed: f64,
    pub gpu_speed: f64,
    pub memory_bytes: u64,
}

impl Node {
    pub fn slots_for(&self, kind: ResourceKind) -> usize {
        match kind { ResourceKind::Cpu => self.cpu_slots, ResourceKind::Gpu => self.gpu_slots, ResourceKind::Any => self.cpu_slots + self.gpu_slots }
    }
    pub fn speed_for(&self, kind: ResourceKind) -> f64 {
        match kind {
            ResourceKind::Cpu => self.cpu_speed,
            ResourceKind::Gpu => self.gpu_speed,
            ResourceKind::Any if self.gpu_slots > 0 => self.gpu_speed.max(if self.cpu_slots > 0 { self.cpu_speed } else { 0.0 }),
            ResourceKind::Any => self.cpu_speed,
        }
    }
    pub fn supports(&self, kind: ResourceKind) -> bool { self.slots_for(kind) > 0 }
}

#[derive(Clone, Debug)]
pub struct Link {
    pub from: String,
    pub to: String,
    pub bandwidth_bytes_per_ms: f64,
    pub latency_ms: f64,
}

#[derive(Clone, Debug)]
pub struct Cluster { pub nodes: Vec<Node>, pub links: Vec<Link>, pub tasks: Vec<Task> }

impl Cluster {
    pub fn validate(&self) -> Result<(), String> {
        if self.nodes.is_empty() { return Err("cluster must contain at least one node".into()); }
        let mut node_ids = HashSet::new();
        for node in &self.nodes {
            if !node_ids.insert(node.id.as_str()) { return Err(format!("duplicate node id: {}", node.id)); }
            if (node.cpu_slots > 0 && (!node.cpu_speed.is_finite() || node.cpu_speed <= 0.0))
                || (node.gpu_slots > 0 && (!node.gpu_speed.is_finite() || node.gpu_speed <= 0.0)) {
                return Err(format!("node {} has invalid speed for an enabled resource", node.id));
            }
        }
        let mut task_ids = HashSet::new();
        for task in &self.tasks {
            if !task_ids.insert(task.id) { return Err(format!("duplicate task id: {}", task.id)); }
            if !task.duration_ms.is_finite() || task.duration_ms <= 0.0 { return Err(format!("task {} must have a positive finite duration", task.id)); }
            if !self.nodes.iter().any(|n| n.supports(task.resource)) { return Err(format!("no node supports task {} resource requirement", task.id)); }
            if let Some(source) = &task.input_node {
                if !self.nodes.iter().any(|n| &n.id == source) { return Err(format!("task {} references unknown input node {}", task.id, source)); }
            }
        }
        for task in &self.tasks {
            for dep in &task.dependencies {
                if !task_ids.contains(dep) { return Err(format!("task {} depends on missing task {}", task.id, dep)); }
                if *dep == task.id { return Err(format!("task {} depends on itself", task.id)); }
            }
        }
        for link in &self.links {
            if !self.nodes.iter().any(|n| n.id == link.from) || !self.nodes.iter().any(|n| n.id == link.to)
                || link.from == link.to
                || !link.bandwidth_bytes_per_ms.is_finite() || link.bandwidth_bytes_per_ms <= 0.0
                || !link.latency_ms.is_finite() || link.latency_ms < 0.0 {
                return Err(format!("invalid link {} -> {}", link.from, link.to));
            }
        }
        Ok(())
    }
}
