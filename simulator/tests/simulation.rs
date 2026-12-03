use crusade_net_simulator::scenarios::heterogeneous_pipeline;
use crusade_net_simulator::{simulate, Cluster, Link, Node, ResourceKind, SchedulingPolicy, Task};

#[test]
fn all_baseline_policies_complete_reference_workload() {
    let cluster = heterogeneous_pipeline();
    for policy in [
        SchedulingPolicy::Fifo,
        SchedulingPolicy::RoundRobin,
        SchedulingPolicy::CapabilityAware,
        SchedulingPolicy::LocalityAware,
    ] {
        let report = simulate(&cluster, policy).expect("scenario should complete");
        assert_eq!(report.completed_tasks, cluster.tasks.len());
        assert_eq!(report.scheduling_decisions, cluster.tasks.len());
        assert!(report.makespan_ms > 0.0);
        assert!(report.aggregate_utilization > 0.0);
        assert!(report.aggregate_utilization <= 1.0);
    }
}

#[test]
fn transfer_cost_is_accounted_for() {
    let report = simulate(&heterogeneous_pipeline(), SchedulingPolicy::CapabilityAware).unwrap();
    assert!(report.transferred_bytes > 0);
    assert!(report.transfer_time_ms > 0.0);
}

#[test]
fn cpu_and_gpu_slots_are_independently_reserved() {
    let cluster = Cluster {
        nodes: vec![Node {
            id: "mixed".into(), cpu_slots: 1, gpu_slots: 1,
            cpu_speed: 1.0, gpu_speed: 4.0, memory_bytes: 1024,
        }],
        links: vec![],
        tasks: vec![
            Task { id: 0, duration_ms: 100.0, resource: ResourceKind::Cpu, dependencies: vec![], input_bytes: 0, input_node: None },
            Task { id: 1, duration_ms: 100.0, resource: ResourceKind::Gpu, dependencies: vec![], input_bytes: 0, input_node: None },
        ],
    };
    let report = simulate(&cluster, SchedulingPolicy::Fifo).unwrap();
    assert!((report.makespan_ms - 100.0).abs() < 1e-9);
}

#[test]
fn dependency_chain_is_not_run_concurrently() {
    let cluster = Cluster {
        nodes: vec![Node {
            id: "cpu".into(), cpu_slots: 4, gpu_slots: 0,
            cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 1024,
        }],
        links: vec![],
        tasks: vec![
            Task { id: 0, duration_ms: 10.0, resource: ResourceKind::Cpu, dependencies: vec![], input_bytes: 0, input_node: None },
            Task { id: 1, duration_ms: 20.0, resource: ResourceKind::Cpu, dependencies: vec![0], input_bytes: 0, input_node: None },
        ],
    };
    let report = simulate(&cluster, SchedulingPolicy::Fifo).unwrap();
    assert!((report.makespan_ms - 30.0).abs() < 1e-9);
}

#[test]
fn missing_network_path_is_reported() {
    let cluster = Cluster {
        nodes: vec![
            Node { id: "a".into(), cpu_slots: 1, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 1024 },
            Node { id: "b".into(), cpu_slots: 1, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 1024 },
        ],
        links: vec![],
        tasks: vec![Task { id: 0, duration_ms: 10.0, resource: ResourceKind::Cpu, dependencies: vec![], input_bytes: 100, input_node: Some("a".into()) }],
    };
    let result = simulate(&cluster, SchedulingPolicy::CapabilityAware);
    assert!(result.is_err());
}

#[test]
fn cyclic_dependencies_are_detected_as_deadlock() {
    let cluster = Cluster {
        nodes: vec![Node {
            id: "cpu".into(), cpu_slots: 1, gpu_slots: 0,
            cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 1024,
        }],
        links: vec![],
        tasks: vec![
            Task { id: 0, duration_ms: 10.0, resource: ResourceKind::Cpu, dependencies: vec![1], input_bytes: 0, input_node: None },
            Task { id: 1, duration_ms: 10.0, resource: ResourceKind::Cpu, dependencies: vec![0], input_bytes: 0, input_node: None },
        ],
    };
    assert!(simulate(&cluster, SchedulingPolicy::Fifo).is_err());
}
