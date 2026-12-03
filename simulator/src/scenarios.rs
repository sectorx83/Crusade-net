use crate::model::{Cluster, Link, Node, ResourceKind, Task};

/// A deterministic mixed CPU/GPU pipeline used as the first reference experiment.
pub fn heterogeneous_pipeline() -> Cluster {
    Cluster {
        nodes: vec![
            Node { id: "node-a".into(), cpu_slots: 4, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 16 * 1024 * 1024 * 1024 },
            Node { id: "node-b".into(), cpu_slots: 2, gpu_slots: 1, cpu_speed: 1.4, gpu_speed: 5.0, memory_bytes: 32 * 1024 * 1024 * 1024 },
        ],
        links: vec![
            Link { from: "node-a".into(), to: "node-b".into(), bandwidth_bytes_per_ms: 125_000.0, latency_ms: 0.8 },
            Link { from: "node-b".into(), to: "node-a".into(), bandwidth_bytes_per_ms: 125_000.0, latency_ms: 0.8 },
        ],
        tasks: vec![
            Task { id: 0, duration_ms: 120.0, resource: ResourceKind::Cpu, dependencies: vec![], input_bytes: 0, input_node: None },
            Task { id: 1, duration_ms: 180.0, resource: ResourceKind::Cpu, dependencies: vec![], input_bytes: 0, input_node: None },
            Task { id: 2, duration_ms: 300.0, resource: ResourceKind::Gpu, dependencies: vec![], input_bytes: 8_000_000, input_node: Some("node-a".into()) },
            Task { id: 3, duration_ms: 90.0, resource: ResourceKind::Cpu, dependencies: vec![0, 1], input_bytes: 2_000_000, input_node: Some("node-a".into()) },
            Task { id: 4, duration_ms: 240.0, resource: ResourceKind::Gpu, dependencies: vec![2], input_bytes: 16_000_000, input_node: Some("node-b".into()) },
            Task { id: 5, duration_ms: 160.0, resource: ResourceKind::Any, dependencies: vec![3, 4], input_bytes: 4_000_000, input_node: Some("node-b".into()) },
        ],
    }
}
