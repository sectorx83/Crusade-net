use crusade_net_simulator::scenarios::{heterogeneous_pipeline, intermediate_data_dag, shared_link_contention, workload_suite};
use crusade_net_simulator::{simulate, Cluster, Node, ResourceKind, SchedulingPolicy, Task};

const POLICIES: [SchedulingPolicy; 5] = [SchedulingPolicy::Fifo, SchedulingPolicy::RoundRobin, SchedulingPolicy::CapabilityAware, SchedulingPolicy::LocalityAware, SchedulingPolicy::CostAware];

#[test]
fn all_baseline_policies_complete_reference_workload() {
    let cluster = heterogeneous_pipeline();
    for policy in POLICIES {
        let report = simulate(&cluster, policy).expect("scenario should complete");
        assert_eq!(report.completed_tasks, cluster.tasks.len());
        assert_eq!(report.scheduling_decisions, cluster.tasks.len());
        assert!(report.makespan_ms > 0.0);
        assert!(report.aggregate_utilization > 0.0);
        assert!(report.aggregate_utilization <= 1.0);
    }
}

#[test]
fn all_workload_families_complete_under_every_policy() {
    let suite = workload_suite();
    assert!(suite.len() >= 8);
    for (name, cluster) in suite {
        for policy in POLICIES {
            let report = simulate(&cluster, policy).unwrap_or_else(|error| panic!("{name} failed under {}: {error}", policy.name()));
            assert_eq!(report.completed_tasks, cluster.tasks.len(), "{name}");
            assert_eq!(report.scheduling_decisions, cluster.tasks.len(), "{name}");
            assert!(report.makespan_ms.is_finite() && report.makespan_ms > 0.0, "{name}");
            assert!(report.aggregate_utilization.is_finite(), "{name}");
        }
    }
}

#[test]
fn workload_suite_is_deterministic() {
    let first = workload_suite();
    let second = workload_suite();
    for ((name_a, a), (name_b, b)) in first.iter().zip(second.iter()) {
        assert_eq!(name_a, name_b);
        for policy in POLICIES {
            let ra = simulate(a, policy).unwrap();
            let rb = simulate(b, policy).unwrap();
            assert!((ra.makespan_ms - rb.makespan_ms).abs() < 1e-9);
            assert_eq!(ra.transferred_bytes, rb.transferred_bytes);
        }
    }
}

#[test]
fn dependency_outputs_are_transferred_to_consumer() {
    let cluster = intermediate_data_dag();
    let report = simulate(&cluster, SchedulingPolicy::Fifo).unwrap();
    assert_eq!(report.transferred_bytes, 20_000_000);
    assert!(report.transfer_time_ms > 0.0);
}

#[test]
fn shared_link_requests_queue_and_increase_makespan() {
    let cluster = shared_link_contention();
    let report = simulate(&cluster, SchedulingPolicy::Fifo).unwrap();
    assert!(report.network_queue_wait_ms > 0.0);
    assert_eq!(report.transferred_bytes, 40_000_000);
    assert!(report.makespan_ms > 100.0);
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
        nodes: vec![Node { id: "mixed".into(), cpu_slots: 1, gpu_slots: 1, cpu_speed: 1.0, gpu_speed: 4.0, memory_bytes: 1024 }],
        links: vec![],
        tasks: vec![
            Task { id: 0, duration_ms: 100.0, resource: ResourceKind::Cpu, dependencies: vec![], input_bytes: 0, input_node: None, output_bytes: 0 },
            Task { id: 1, duration_ms: 100.0, resource: ResourceKind::Gpu, dependencies: vec![], input_bytes: 0, input_node: None, output_bytes: 0 },
        ],
    };
    let report = simulate(&cluster, SchedulingPolicy::Fifo).unwrap();
    assert!((report.makespan_ms - 100.0).abs() < 1e-9);
}

#[test]
fn dependency_chain_is_not_run_concurrently() {
    let cluster = Cluster {
        nodes: vec![Node { id: "cpu".into(), cpu_slots: 4, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 1024 }],
        links: vec![],
        tasks: vec![
            Task { id: 0, duration_ms: 10.0, resource: ResourceKind::Cpu, dependencies: vec![], input_bytes: 0, input_node: None, output_bytes: 0 },
            Task { id: 1, duration_ms: 20.0, resource: ResourceKind::Cpu, dependencies: vec![0], input_bytes: 0, input_node: None, output_bytes: 0 },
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
            Node { id: "b".into(), cpu_slots: 1, gpu_slots: 0, cpu_speed: 2.0, gpu_speed: 1.0, memory_bytes: 1024 },
        ],
        links: vec![],
        tasks: vec![Task { id: 0, duration_ms: 10.0, resource: ResourceKind::Cpu, dependencies: vec![], input_bytes: 100, input_node: Some("a".into()), output_bytes: 0 }],
    };
    assert!(simulate(&cluster, SchedulingPolicy::CapabilityAware).is_err());
}

#[test]
fn cyclic_dependencies_are_detected_as_deadlock() {
    let cluster = Cluster {
        nodes: vec![Node { id: "cpu".into(), cpu_slots: 1, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 1024 }],
        links: vec![],
        tasks: vec![
            Task { id: 0, duration_ms: 10.0, resource: ResourceKind::Cpu, dependencies: vec![1], input_bytes: 0, input_node: None, output_bytes: 0 },
            Task { id: 1, duration_ms: 10.0, resource: ResourceKind::Cpu, dependencies: vec![0], input_bytes: 0, input_node: None, output_bytes: 0 },
        ],
    };
    assert!(simulate(&cluster, SchedulingPolicy::Fifo).is_err());
}
#[test]
fn cost_aware_policy_prefers_local_data_when_transfer_dominates() {
    let cluster = Cluster {
        nodes: vec![
            Node { id: "data-local".into(), cpu_slots: 1, gpu_slots: 0, cpu_speed: 1.0, gpu_speed: 1.0, memory_bytes: 1024 },
            Node { id: "fast-remote".into(), cpu_slots: 1, gpu_slots: 0, cpu_speed: 8.0, gpu_speed: 1.0, memory_bytes: 1024 },
        ],
        links: vec![
            crusade_net_simulator::Link { from: "data-local".into(), to: "fast-remote".into(), bandwidth_bytes_per_ms: 10_000.0, latency_ms: 1.0 },
            crusade_net_simulator::Link { from: "fast-remote".into(), to: "data-local".into(), bandwidth_bytes_per_ms: 10_000.0, latency_ms: 1.0 },
        ],
        tasks: vec![Task { id: 0, duration_ms: 100.0, resource: ResourceKind::Cpu, dependencies: vec![], input_bytes: 10_000_000, input_node: Some("data-local".into()), output_bytes: 0 }],
    };
    let report = simulate(&cluster, SchedulingPolicy::CostAware).unwrap();
    assert_eq!(report.transferred_bytes, 0);
    assert!((report.makespan_ms - 100.0).abs() < 1e-9);
}

#[test]
fn cost_aware_policy_accounts_for_dependency_output_location() {
    let cluster = intermediate_data_dag();
    let report = simulate(&cluster, SchedulingPolicy::CostAware).unwrap();
    assert_eq!(report.completed_tasks, cluster.tasks.len());
    assert!(report.makespan_ms > 0.0);
}
