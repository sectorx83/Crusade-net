use crate::model::{Cluster, Link, Node, ResourceKind, Task};
fn node(id: &str, cpu_slots: usize, gpu_slots: usize, cpu_speed: f64, gpu_speed: f64) -> Node {
    Node { id: id.into(), cpu_slots, gpu_slots, cpu_speed, gpu_speed, memory_bytes: 32 * 1024 * 1024 * 1024 }
}
fn link(from: &str, to: &str, bandwidth: f64, latency: f64) -> Link {
    Link { from: from.into(), to: to.into(), bandwidth_bytes_per_ms: bandwidth, latency_ms: latency }
}
fn task(id: usize, duration_ms: f64, resource: ResourceKind, dependencies: &[usize], input_bytes: u64, input_node: Option<&str>) -> Task {
    Task { id, duration_ms, resource, dependencies: dependencies.to_vec(), input_bytes, input_node: input_node.map(str::to_owned), output_bytes: 0 }
}
fn producing(mut task: Task, output_bytes: u64) -> Task { task.output_bytes = output_bytes; task }

pub fn heterogeneous_pipeline() -> Cluster {
    Cluster {
        nodes: vec![node("node-a", 4, 0, 1.0, 1.0), node("node-b", 2, 1, 1.4, 5.0)],
        links: vec![link("node-a", "node-b", 125_000.0, 0.8), link("node-b", "node-a", 125_000.0, 0.8)],
        tasks: vec![
            task(0, 120.0, ResourceKind::Cpu, &[], 0, None), task(1, 180.0, ResourceKind::Cpu, &[], 0, None),
            task(2, 300.0, ResourceKind::Gpu, &[], 8_000_000, Some("node-a")),
            task(3, 90.0, ResourceKind::Cpu, &[0, 1], 2_000_000, Some("node-a")),
            task(4, 240.0, ResourceKind::Gpu, &[2], 16_000_000, Some("node-b")),
            task(5, 160.0, ResourceKind::Any, &[3, 4], 4_000_000, Some("node-b")),
        ],
    }
}
pub fn cpu_parallel_batch() -> Cluster {
    Cluster { nodes: vec![node("cpu-small", 2, 0, 1.0, 1.0), node("cpu-fast", 4, 0, 2.2, 1.0)], links: vec![],
        tasks: (0..16).map(|i| task(i, 80.0 + (i % 4) as f64 * 15.0, ResourceKind::Cpu, &[], 0, None)).collect() }
}
pub fn gpu_batch() -> Cluster {
    let mut tasks = vec![task(0, 45.0, ResourceKind::Cpu, &[], 0, None)];
    for i in 1..=10 { tasks.push(task(i, 420.0 + (i % 3) as f64 * 35.0, ResourceKind::Gpu, &[0], 2_000_000, Some("cpu-node"))); }
    Cluster { nodes: vec![node("cpu-node", 4, 0, 1.0, 1.0), node("accelerator", 2, 2, 1.2, 6.0)],
        links: vec![link("cpu-node", "accelerator", 500_000.0, 0.4), link("accelerator", "cpu-node", 500_000.0, 0.4)], tasks }
}
pub fn dependency_chain() -> Cluster {
    let tasks = (0..12).map(|i| { let deps = if i == 0 { vec![] } else { vec![i - 1] }; task(i, 55.0 + (i % 3) as f64 * 10.0, ResourceKind::Cpu, &deps, 0, None) }).collect();
    Cluster { nodes: vec![node("chain-a", 4, 0, 1.0, 1.0), node("chain-b", 4, 0, 2.0, 1.0)], links: vec![], tasks }
}
pub fn data_locality() -> Cluster {
    let tasks = (0..12).map(|i| { let source = if i % 2 == 0 { "store-a" } else { "store-b" }; task(i, 95.0 + (i % 4) as f64 * 12.0, ResourceKind::Cpu, &[], 24_000_000, Some(source)) }).collect();
    Cluster { nodes: vec![node("store-a", 2, 0, 1.2, 1.0), node("store-b", 2, 0, 1.1, 1.0), node("compute", 8, 0, 2.4, 1.0)],
        links: vec![link("store-a", "compute", 90_000.0, 2.5), link("compute", "store-a", 90_000.0, 2.5), link("store-b", "compute", 700_000.0, 0.3), link("compute", "store-b", 700_000.0, 0.3), link("store-a", "store-b", 150_000.0, 1.5), link("store-b", "store-a", 150_000.0, 1.5)], tasks }
}
pub fn intermediate_data_dag() -> Cluster {
    Cluster {
        nodes: vec![node("producer", 0, 2, 1.0, 1.0), node("consumer", 4, 0, 1.5, 1.0)],
        links: vec![link("producer", "consumer", 100_000.0, 1.0), link("consumer", "producer", 100_000.0, 1.0)],
        tasks: vec![
            producing(task(0, 40.0, ResourceKind::Gpu, &[], 0, None), 8_000_000),
            producing(task(1, 45.0, ResourceKind::Gpu, &[], 0, None), 12_000_000),
            task(2, 80.0, ResourceKind::Cpu, &[0, 1], 0, None),
        ],
    }
}
pub fn shared_link_contention() -> Cluster {
    Cluster {
        nodes: vec![node("source", 0, 0, 1.0, 1.0), node("remote", 4, 0, 1.0, 1.0)],
        links: vec![link("source", "remote", 100_000.0, 0.5), link("remote", "source", 100_000.0, 0.5)],
        tasks: (0..4).map(|i| task(i, 30.0, ResourceKind::Cpu, &[], 10_000_000, Some("source"))).collect(),
    }
}
pub fn mixed_dag() -> Cluster {
    Cluster {
        nodes: vec![node("edge", 4, 0, 1.0, 1.0), node("hybrid", 4, 1, 1.8, 5.5)],
        links: vec![link("edge", "hybrid", 180_000.0, 1.2), link("hybrid", "edge", 100_000.0, 1.8)],
        tasks: vec![
            producing(task(0, 130.0, ResourceKind::Cpu, &[], 0, None), 6_000_000),
            producing(task(1, 170.0, ResourceKind::Cpu, &[], 0, None), 10_000_000),
            task(2, 360.0, ResourceKind::Gpu, &[], 18_000_000, Some("edge")),
            task(3, 210.0, ResourceKind::Cpu, &[0], 8_000_000, Some("hybrid")),
            task(4, 290.0, ResourceKind::Gpu, &[1], 12_000_000, Some("edge")),
            task(5, 110.0, ResourceKind::Cpu, &[2, 3], 4_000_000, Some("hybrid")),
            task(6, 190.0, ResourceKind::Any, &[4, 5], 10_000_000, Some("edge")),
        ],
    }
}
pub fn network_constrained() -> Cluster {
    Cluster { nodes: vec![node("data", 2, 0, 1.0, 1.0), node("remote-compute", 8, 0, 3.0, 1.0)],
        links: vec![link("data", "remote-compute", 18_000.0, 8.0), link("remote-compute", "data", 18_000.0, 8.0)],
        tasks: (0..8).map(|i| task(i, 70.0 + (i % 3) as f64 * 10.0, ResourceKind::Cpu, &[], 32_000_000, Some("data"))).collect() }
}
pub fn workload_suite() -> Vec<(&'static str, Cluster)> {
    vec![
        ("cpu-parallel", cpu_parallel_batch()), ("gpu-batch", gpu_batch()),
        ("dependency-chain", dependency_chain()), ("data-locality", data_locality()),
        ("intermediate-data-dag", intermediate_data_dag()), ("shared-link-contention", shared_link_contention()),
        ("mixed-dag", mixed_dag()), ("network-constrained", network_constrained()),
        ("reference-pipeline", heterogeneous_pipeline()),
    ]
}
