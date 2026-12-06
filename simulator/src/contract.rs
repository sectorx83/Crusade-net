//! Versioned, bounded workload contract and deterministic compiler.
//!
//! Version 1 is currently an in-process typed API. A wire-format parser is
//! intentionally separate and is not implied by these Rust data structures.
use std::collections::{HashMap, HashSet, VecDeque};

use crate::model::{Cluster, Link, Node, ResourceKind, Task};

pub const CONTRACT_VERSION_V1: u32 = 1;
pub const MAX_NODES: usize = 256;
pub const MAX_LINKS: usize = 65_536;
pub const MAX_TASKS: usize = 100_000;
pub const MAX_DEPENDENCIES: usize = 1_000_000;
pub const MAX_ID_BYTES: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceRequirement { Cpu, Gpu, Any }
impl From<ResourceRequirement> for ResourceKind {
    fn from(value: ResourceRequirement) -> Self {
        match value { ResourceRequirement::Cpu => Self::Cpu, ResourceRequirement::Gpu => Self::Gpu, ResourceRequirement::Any => Self::Any }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeDescriptor {
    pub id: String,
    pub cpu_slots: usize,
    pub gpu_slots: usize,
    pub cpu_speed: f64,
    pub gpu_speed: f64,
    pub memory_bytes: u64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LinkDescriptor {
    pub from: String,
    pub to: String,
    pub bandwidth_bytes_per_ms: f64,
    pub latency_ms: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TaskDescriptor {
    pub id: usize,
    pub duration_ms: f64,
    pub resource: ResourceRequirement,
    pub dependencies: Vec<usize>,
    pub input_bytes: u64,
    pub input_node: Option<String>,
    pub output_bytes: u64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct WorkloadContract {
    pub version: u32,
    pub nodes: Vec<NodeDescriptor>,
    pub links: Vec<LinkDescriptor>,
    pub tasks: Vec<TaskDescriptor>,
}

impl WorkloadContract {
    /// Validate limits, references, uniqueness, DAG acyclicity and model invariants.
    pub fn validate(&self) -> Result<(), String> {
        if self.version != CONTRACT_VERSION_V1 {
            return Err(format!("unsupported workload contract version {}", self.version));
        }
        if self.nodes.is_empty() || self.nodes.len() > MAX_NODES {
            return Err(format!("node count must be between 1 and {MAX_NODES}"));
        }
        if self.links.len() > MAX_LINKS { return Err(format!("link count exceeds {MAX_LINKS}")); }
        if self.tasks.is_empty() || self.tasks.len() > MAX_TASKS {
            return Err(format!("task count must be between 1 and {MAX_TASKS}"));
        }
        let dependency_count: usize = self.tasks.iter().try_fold(0usize, |sum, task| sum.checked_add(task.dependencies.len()))
            .ok_or_else(|| "dependency count overflow".to_owned())?;
        if dependency_count > MAX_DEPENDENCIES { return Err(format!("dependency count exceeds {MAX_DEPENDENCIES}")); }

        let mut node_ids = HashSet::new();
        for node in &self.nodes {
            validate_id(&node.id, "node")?;
            if !node_ids.insert(node.id.as_str()) { return Err(format!("duplicate node id: {}", node.id)); }
        }
        let mut task_ids = HashSet::new();
        for task in &self.tasks {
            if !task_ids.insert(task.id) { return Err(format!("duplicate task id: {}", task.id)); }
            if !task.duration_ms.is_finite() || task.duration_ms <= 0.0 {
                return Err(format!("task {} duration must be positive and finite", task.id));
            }
            if let Some(source) = &task.input_node {
                validate_id(source, "input node")?;
                if !node_ids.contains(source.as_str()) { return Err(format!("task {} references unknown input node {source}", task.id)); }
            }
            let mut unique = HashSet::new();
            for dep in &task.dependencies {
                if !unique.insert(*dep) { return Err(format!("task {} repeats dependency {dep}", task.id)); }
                if *dep == task.id { return Err(format!("task {} depends on itself", task.id)); }
            }
        }
        for task in &self.tasks {
            for dep in &task.dependencies {
                if !task_ids.contains(dep) { return Err(format!("task {} depends on missing task {dep}", task.id)); }
            }
        }
        let mut link_keys = HashSet::new();
        for link in &self.links {
            validate_id(&link.from, "link source")?;
            validate_id(&link.to, "link destination")?;
            if !node_ids.contains(link.from.as_str()) || !node_ids.contains(link.to.as_str()) || link.from == link.to
                || !link.bandwidth_bytes_per_ms.is_finite() || link.bandwidth_bytes_per_ms <= 0.0
                || !link.latency_ms.is_finite() || link.latency_ms < 0.0 {
                return Err(format!("invalid link {} -> {}", link.from, link.to));
            }
            if !link_keys.insert((link.from.as_str(), link.to.as_str())) {
                return Err(format!("duplicate directed link {} -> {}", link.from, link.to));
            }
        }
        // Kahn's algorithm detects cycles without recursion or stack growth.
        let mut indegree: HashMap<usize, usize> = self.tasks.iter().map(|t| (t.id, t.dependencies.len())).collect();
        let mut consumers: HashMap<usize, Vec<usize>> = HashMap::new();
        for task in &self.tasks {
            for dep in &task.dependencies { consumers.entry(*dep).or_default().push(task.id); }
        }
        let mut ready: VecDeque<usize> = indegree.iter().filter_map(|(id, degree)| (*degree == 0).then_some(*id)).collect();
        let mut visited = 0usize;
        while let Some(id) = ready.pop_front() {
            visited += 1;
            if let Some(next) = consumers.get(&id) {
                for consumer in next {
                    let degree = indegree.get_mut(consumer).expect("validated task reference");
                    *degree -= 1;
                    if *degree == 0 { ready.push_back(*consumer); }
                }
            }
        }
        if visited != self.tasks.len() { return Err("task graph contains a dependency cycle".into()); }

        // Reuse the simulator's canonical model validation for enabled resource
        // speeds and resource support, keeping contract and execution rules aligned.
        self.compile_unchecked().validate()
    }

    /// Compile into the existing simulator model, preserving task and descriptor order.
    pub fn compile(&self) -> Result<Cluster, String> {
        self.validate()?;
        Ok(self.compile_unchecked())
    }

    fn compile_unchecked(&self) -> Cluster {
        Cluster {
            nodes: self.nodes.iter().map(|n| Node {
                id: n.id.clone(), cpu_slots: n.cpu_slots, gpu_slots: n.gpu_slots,
                cpu_speed: n.cpu_speed, gpu_speed: n.gpu_speed, memory_bytes: n.memory_bytes,
            }).collect(),
            links: self.links.iter().map(|l| Link {
                from: l.from.clone(), to: l.to.clone(),
                bandwidth_bytes_per_ms: l.bandwidth_bytes_per_ms, latency_ms: l.latency_ms,
            }).collect(),
            tasks: self.tasks.iter().map(|t| Task {
                id: t.id, duration_ms: t.duration_ms, resource: t.resource.into(),
                dependencies: t.dependencies.clone(), input_bytes: t.input_bytes,
                input_node: t.input_node.clone(), output_bytes: t.output_bytes,
            }).collect(),
        }
    }
}

fn validate_id(value: &str, field: &str) -> Result<(), String> {
    if value.is_empty() || value.len() > MAX_ID_BYTES
        || !value.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.')) {
        return Err(format!("{field} id must be 1..={MAX_ID_BYTES} ASCII letters, digits, '.', '_' or '-'"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{simulate, SchedulingPolicy};

    fn fixture() -> WorkloadContract {
        WorkloadContract {
            version: CONTRACT_VERSION_V1,
            nodes: vec![NodeDescriptor { id: "worker-1".into(), cpu_slots: 2, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 1024 }],
            links: vec![],
            tasks: vec![
                TaskDescriptor { id: 9, duration_ms: 10.0, resource: ResourceRequirement::Cpu, dependencies: vec![], input_bytes: 0, input_node: None, output_bytes: 32 },
                TaskDescriptor { id: 3, duration_ms: 5.0, resource: ResourceRequirement::Cpu, dependencies: vec![9], input_bytes: 16, input_node: Some("worker-1".into()), output_bytes: 0 },
            ],
        }
    }

    #[test]
    fn v1_compiles_deterministically_and_runs_in_existing_engine() {
        let contract = fixture();
        let first = contract.compile().unwrap();
        let second = contract.compile().unwrap();
        assert_eq!(first.nodes.len(), second.nodes.len());
        assert_eq!(first.tasks.iter().map(|t| t.id).collect::<Vec<_>>(), vec![9, 3]);
        assert_eq!(first.tasks[1].dependencies, vec![9]);
        let report = simulate(&first, SchedulingPolicy::Fifo).unwrap();
        assert_eq!(report.completed_tasks, 2);
        assert_eq!(report.scheduling_decisions, 2);
    }

    #[test]
    fn rejects_unsupported_version_and_duplicate_or_missing_references() {
        let mut contract = fixture();
        contract.version = 2;
        assert!(contract.validate().unwrap_err().contains("unsupported"));
        let mut contract = fixture();
        contract.tasks[1].dependencies = vec![9, 9];
        assert!(contract.validate().unwrap_err().contains("repeats dependency"));
        let mut contract = fixture();
        contract.tasks[1].dependencies = vec![404];
        assert!(contract.validate().unwrap_err().contains("missing task"));
    }

    #[test]
    fn rejects_cycles_duplicate_links_and_unbounded_identifiers() {
        let mut contract = fixture();
        contract.tasks[0].dependencies = vec![3];
        assert!(contract.validate().unwrap_err().contains("cycle"));
        let mut contract = fixture();
        let link = LinkDescriptor { from: "worker-1".into(), to: "other".into(), bandwidth_bytes_per_ms: 1.0, latency_ms: 0.0 };
        contract.nodes.push(NodeDescriptor { id: "other".into(), cpu_slots: 1, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 0 });
        contract.links = vec![link.clone(), link];
        assert!(contract.validate().unwrap_err().contains("duplicate directed link"));
        let mut contract = fixture();
        contract.nodes[0].id = "bad/id".into();
        assert!(contract.validate().unwrap_err().contains("node id"));
    }

    #[test]
    fn rejects_resource_and_link_parameters_that_cannot_execute() {
        let mut contract = fixture();
        contract.nodes[0].cpu_speed = f64::NAN;
        assert!(contract.validate().unwrap_err().contains("invalid speed"));

        let mut contract = fixture();
        contract.nodes[0].cpu_slots = 0;
        assert!(contract.validate().unwrap_err().contains("no node supports"));

        let mut contract = fixture();
        contract.nodes.push(NodeDescriptor { id: "worker-2".into(), cpu_slots: 1, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 0 });
        contract.links.push(LinkDescriptor { from: "worker-1".into(), to: "worker-2".into(), bandwidth_bytes_per_ms: f64::INFINITY, latency_ms: 0.0 });
        assert!(contract.validate().unwrap_err().contains("invalid link"));

        let mut contract = fixture();
        contract.links.push(LinkDescriptor { from: "worker-1".into(), to: "missing".into(), bandwidth_bytes_per_ms: 1.0, latency_ms: 0.0 });
        assert!(contract.validate().unwrap_err().contains("invalid link"));
    }

    #[test]
    fn rejects_non_finite_task_duration_and_duplicate_task_ids() {
        let mut contract = fixture();
        contract.tasks[0].duration_ms = f64::INFINITY;
        assert!(contract.validate().unwrap_err().contains("duration"));

        let mut contract = fixture();
        contract.tasks[1].id = contract.tasks[0].id;
        assert!(contract.validate().unwrap_err().contains("duplicate task"));
    }

    #[test]
    fn rejects_graphs_over_declared_limits() {
        let mut contract = fixture();
        contract.nodes = (0..=MAX_NODES).map(|i| NodeDescriptor {
            id: format!("n{i}"), cpu_slots: 1, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 0,
        }).collect();
        assert!(contract.validate().unwrap_err().contains("node count"));
    }
}
