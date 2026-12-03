use std::fs;

use crusade_net_simulator::analysis::{analyze_sweep, PolicySummary};
use crusade_net_simulator::calibration::CalibrationProfile;
use crusade_net_simulator::scenarios::{heterogeneous_pipeline, workload_suite};
use crusade_net_simulator::sweep::{run_parameter_sweep, SweepRecord};
use crusade_net_simulator::{simulate, SchedulingPolicy};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(index) = args.iter().position(|arg| arg == "--calibrate") {
        let Some(path) = args.get(index + 1) else {
            eprintln!("usage: crusade-sim --calibrate <profile.csv>");
            std::process::exit(2);
        };
        let input = fs::read_to_string(path).unwrap_or_else(|error| {
            eprintln!("cannot read calibration profile {path}: {error}");
            std::process::exit(2);
        });
        let profile = CalibrationProfile::from_csv(&input).unwrap_or_else(|error| {
            eprintln!("invalid calibration profile: {error}");
            std::process::exit(2);
        });
        let mut cluster = heterogeneous_pipeline();
        profile.apply(&mut cluster).unwrap_or_else(|error| {
            eprintln!("cannot apply calibration profile: {error}");
            std::process::exit(2);
        });
        println!("calibration_measurements,policy,makespan_ms,sequential_baseline_ms,speedup,efficiency,aggregate_utilization,transferred_bytes,transfer_time_ms,network_queue_wait_ms,completed_tasks,scheduling_decisions");
        for policy in [
            SchedulingPolicy::Fifo, SchedulingPolicy::RoundRobin,
            SchedulingPolicy::CapabilityAware, SchedulingPolicy::LocalityAware,
            SchedulingPolicy::CostAware,
        ] {
            match simulate(&cluster, policy) {
                Ok(report) => println!(
                    "{},{},{:.3},{:.3},{:.4},{:.4},{:.4},{},{:.3},{:.3},{},{}",
                    profile.measurement_count(), report.policy, report.makespan_ms,
                    report.sequential_baseline_ms, report.speedup, report.efficiency,
                    report.aggregate_utilization, report.transferred_bytes,
                    report.transfer_time_ms, report.network_queue_wait_ms,
                    report.completed_tasks, report.scheduling_decisions
                ),
                Err(error) => {
                    eprintln!("calibrated simulation failed: {error}");
                    std::process::exit(1);
                }
            }
        }
        return;
    }

    if args.iter().any(|arg| arg == "--analyze-sweep") {
        let records = run_parameter_sweep().unwrap_or_else(|error| {
            eprintln!("parameter sweep failed: {error}");
            std::process::exit(1);
        });
        let summaries = analyze_sweep(&records).unwrap_or_else(|error| {
            eprintln!("sweep analysis failed: {error}");
            std::process::exit(1);
        });
        println!("{}", PolicySummary::csv_header());
        for summary in summaries { println!("{}", summary.to_csv()); }
        return;
    }

    if args.iter().any(|arg| arg == "--sweep") {
        match run_parameter_sweep() {
            Ok(records) => {
                println!("{}", SweepRecord::csv_header());
                for record in records { println!("{}", record.to_csv()); }
            }
            Err(error) => {
                eprintln!("parameter sweep failed: {error}");
                std::process::exit(1);
            }
        }
        return;
    }

    let csv = args.iter().any(|arg| arg == "--format=csv" || arg == "--csv");
    let policies = [
        SchedulingPolicy::Fifo, SchedulingPolicy::RoundRobin,
        SchedulingPolicy::CapabilityAware, SchedulingPolicy::LocalityAware,
        SchedulingPolicy::CostAware,
    ];
    if csv {
        println!("scenario,policy,makespan_ms,sequential_baseline_ms,speedup,efficiency,aggregate_utilization,transferred_bytes,transfer_time_ms,network_queue_wait_ms,completed_tasks,scheduling_decisions");
    }
    for (scenario_name, cluster) in workload_suite() {
        for policy in policies {
            match simulate(&cluster, policy) {
                Ok(report) if csv => println!(
                    "{},{},{:.3},{:.3},{:.4},{:.4},{:.4},{},{:.3},{:.3},{},{}",
                    scenario_name, report.policy, report.makespan_ms, report.sequential_baseline_ms,
                    report.speedup, report.efficiency, report.aggregate_utilization,
                    report.transferred_bytes, report.transfer_time_ms, report.network_queue_wait_ms,
                    report.completed_tasks, report.scheduling_decisions
                ),
                Ok(report) => println!("{{\"scenario\":\"{}\",\"report\":{}}}", scenario_name, report.to_json()),
                Err(error) => {
                    eprintln!("simulation failed for {} / {}: {}", scenario_name, policy.name(), error);
                    std::process::exit(1);
                }
            }
        }
    }
}
