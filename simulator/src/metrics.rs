#[derive(Clone, Debug)]
pub struct SimulationReport {
    pub policy: String,
    pub makespan_ms: f64,
    pub sequential_baseline_ms: f64,
    pub speedup: f64,
    pub efficiency: f64,
    pub aggregate_utilization: f64,
    pub transferred_bytes: u64,
    pub transfer_time_ms: f64,
    pub completed_tasks: usize,
    pub scheduling_decisions: usize,
}

impl SimulationReport {
    pub fn to_json(&self) -> String {
        format!(
            "{{\n  \"policy\": \"{}\",\n  \"makespan_ms\": {:.3},\n  \"sequential_baseline_ms\": {:.3},\n  \"speedup\": {:.4},\n  \"efficiency\": {:.4},\n  \"aggregate_utilization\": {:.4},\n  \"transferred_bytes\": {},\n  \"transfer_time_ms\": {:.3},\n  \"completed_tasks\": {},\n  \"scheduling_decisions\": {}\n}}",
            self.policy, self.makespan_ms, self.sequential_baseline_ms, self.speedup,
            self.efficiency, self.aggregate_utilization, self.transferred_bytes,
            self.transfer_time_ms, self.completed_tasks, self.scheduling_decisions
        )
    }
}
