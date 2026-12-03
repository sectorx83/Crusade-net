use crusade_net_simulator::scenarios::heterogeneous_pipeline;
use crusade_net_simulator::{simulate, SchedulingPolicy};

fn main() {
    let cluster = heterogeneous_pipeline();
    let policies = [
        SchedulingPolicy::Fifo,
        SchedulingPolicy::RoundRobin,
        SchedulingPolicy::CapabilityAware,
        SchedulingPolicy::LocalityAware,
    ];
    for policy in policies {
        match simulate(&cluster, policy) {
            Ok(report) => println!("{}", report.to_json()),
            Err(error) => {
                eprintln!("simulation failed for {}: {}", policy.name(), error);
                std::process::exit(1);
            }
        }
    }
}
