//! Matched-configuration analysis for parameter-sweep observations.
use std::collections::{BTreeMap, HashMap};

use crate::sweep::SweepRecord;

#[derive(Clone, Debug)]
pub struct PolicySummary {
    pub scope: String,
    pub policy: String,
    pub configurations: usize,
    pub mean_makespan_ms: f64,
    pub median_makespan_ms: f64,
    pub p95_makespan_ms: f64,
    pub mean_speedup: f64,
    pub mean_utilization: f64,
    pub mean_network_queue_wait_ms: f64,
    /// Mean percentage change in makespan relative to FIFO for matched cases.
    /// Negative values indicate improvement over FIFO.
    pub mean_delta_vs_fifo_pct: f64,
    /// Number of configurations where this policy is tied for the lowest makespan.
    pub best_makespan_wins: usize,
    pub win_rate_pct: f64,
}

type ConfigKey = (String, u64, u64, u64, u64, usize);

fn config_key(record: &SweepRecord) -> ConfigKey {
    (
        record.scenario.clone(),
        record.bandwidth_factor.to_bits(),
        record.latency_factor.to_bits(),
        record.cpu_speed_factor.to_bits(),
        record.gpu_speed_factor.to_bits(),
        record.task_replicas,
    )
}

/// Summarizes every policy globally and separately for each workload family.
/// Policy comparisons use only matched parameter configurations.
pub fn analyze_sweep(records: &[SweepRecord]) -> Result<Vec<PolicySummary>, String> {
    if records.is_empty() {
        return Err("cannot analyze an empty sweep".to_owned());
    }

    let mut by_config: HashMap<ConfigKey, Vec<&SweepRecord>> = HashMap::new();
    let mut by_scope: BTreeMap<String, Vec<&SweepRecord>> = BTreeMap::new();
    by_scope.entry("ALL".to_owned()).or_default();
    for record in records {
        by_config.entry(config_key(record)).or_default().push(record);
        by_scope.entry(record.scenario.clone()).or_default().push(record);
        by_scope.get_mut("ALL").expect("global scope inserted").push(record);
    }

    let mut deltas: HashMap<(String, String), Vec<f64>> = HashMap::new();
    let mut wins: HashMap<(String, String), usize> = HashMap::new();
    let mut config_counts: HashMap<String, usize> = HashMap::new();

    for (key, group) in &by_config {
        // A matched configuration may contain at most one observation per policy.
        // Duplicate rows would otherwise inflate win counts and distort the mean.
        let mut seen_policies = std::collections::HashSet::new();
        for record in group {
            if !record.report.makespan_ms.is_finite() || record.report.makespan_ms <= 0.0 {
                return Err(format!(
                    "configuration {:?} contains a non-positive or non-finite makespan",
                    key
                ));
            }
            let policy_key = record.report.policy.to_ascii_lowercase();
            if !seen_policies.insert(policy_key.clone()) {
                return Err(format!(
                    "configuration {:?} contains duplicate policy observation {}",
                    key, record.report.policy
                ));
            }
        }
        let fifo = group.iter().find(|r| r.report.policy.eq_ignore_ascii_case("fifo"))
            .map(|r| r.report.makespan_ms);
        let best = group.iter().map(|r| r.report.makespan_ms)
            .fold(f64::INFINITY, f64::min);
        let scenario = &group[0].scenario;
        *config_counts.entry(scenario.clone()).or_default() += 1;
        *config_counts.entry("ALL".to_owned()).or_default() += 1;

        for record in group {
            for scope in [scenario.clone(), "ALL".to_owned()] {
                let key = (scope, record.report.policy.clone());
                if (record.report.makespan_ms - best).abs() <= 1e-9 {
                    *wins.entry(key.clone()).or_default() += 1;
                }
                if let Some(base) = fifo {
                    if base > 0.0 {
                        deltas.entry(key).or_default().push(
                            (record.report.makespan_ms - base) / base * 100.0,
                        );
                    }
                }
            }
        }
    }

    let mut summaries = Vec::new();
    for (scope, scoped_records) in by_scope {
        let mut policies: BTreeMap<String, Vec<&SweepRecord>> = BTreeMap::new();
        for record in scoped_records {
            policies.entry(record.report.policy.clone()).or_default().push(record);
        }
        let expected_configs = config_counts.get(&scope).copied().unwrap_or(0);
        for (policy, observations) in policies {
            let mut makespans: Vec<f64> = observations.iter()
                .map(|r| r.report.makespan_ms).collect();
            makespans.sort_by(f64::total_cmp);
            let mean = |values: Vec<f64>| -> f64 {
                if values.is_empty() { 0.0 } else {
                    values.iter().sum::<f64>() / values.len() as f64
                }
            };
            let median = percentile(&makespans, 0.50);
            let p95 = percentile(&makespans, 0.95);
            let mean_makespan = mean(makespans.clone());
            let mean_speedup = mean(observations.iter().map(|r| r.report.speedup).collect());
            let mean_utilization = mean(observations.iter().map(|r| r.report.aggregate_utilization).collect());
            let mean_queue = mean(observations.iter().map(|r| r.report.network_queue_wait_ms).collect());
            let delta_values = deltas.get(&(scope.clone(), policy.clone())).cloned().unwrap_or_default();
            let win_count = wins.get(&(scope.clone(), policy.clone())).copied().unwrap_or(0);
            summaries.push(PolicySummary {
                scope: scope.clone(),
                policy,
                configurations: observations.len(),
                mean_makespan_ms: mean_makespan,
                median_makespan_ms: median,
                p95_makespan_ms: p95,
                mean_speedup,
                mean_utilization,
                mean_network_queue_wait_ms: mean_queue,
                mean_delta_vs_fifo_pct: mean(delta_values),
                best_makespan_wins: win_count,
                win_rate_pct: if expected_configs == 0 { 0.0 } else {
                    win_count as f64 / expected_configs as f64 * 100.0
                },
            });
        }
    }
    Ok(summaries)
}

fn percentile(sorted: &[f64], quantile: f64) -> f64 {
    if sorted.is_empty() { return 0.0; }
    let index = ((sorted.len() as f64 * quantile).ceil() as usize)
        .saturating_sub(1).min(sorted.len() - 1);
    sorted[index]
}

impl PolicySummary {
    pub fn csv_header() -> &'static str {
        "scope,policy,configurations,mean_makespan_ms,median_makespan_ms,p95_makespan_ms,mean_speedup,mean_utilization,mean_network_queue_wait_ms,mean_delta_vs_fifo_pct,best_makespan_wins,win_rate_pct"
    }

    pub fn to_csv(&self) -> String {
        format!(
            "{},{},{},{:.3},{:.3},{:.3},{:.4},{:.4},{:.3},{:.3},{},{:.2}",
            self.scope, self.policy, self.configurations, self.mean_makespan_ms,
            self.median_makespan_ms, self.p95_makespan_ms, self.mean_speedup,
            self.mean_utilization, self.mean_network_queue_wait_ms,
            self.mean_delta_vs_fifo_pct, self.best_makespan_wins, self.win_rate_pct,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::SimulationReport;

    fn record(scenario: &str, policy: &str, makespan: f64) -> SweepRecord {
        SweepRecord {
            scenario: scenario.to_owned(),
            bandwidth_factor: 1.0,
            latency_factor: 1.0,
            cpu_speed_factor: 1.0,
            gpu_speed_factor: 1.0,
            task_replicas: 1,
            report: SimulationReport {
                policy: policy.to_owned(),
                makespan_ms: makespan,
                sequential_baseline_ms: 100.0,
                speedup: 100.0 / makespan,
                efficiency: 0.5,
                aggregate_utilization: 0.5,
                transferred_bytes: 0,
                transfer_time_ms: 0.0,
                network_queue_wait_ms: 0.0,
                completed_tasks: 2,
                scheduling_decisions: 2,
            },
        }
    }

    #[test]
    fn matched_analysis_reports_fifo_delta_and_shared_wins() {
        let records = vec![
            record("cpu", "fifo", 100.0),
            record("cpu", "cost-aware", 80.0),
            record("cpu", "locality-aware", 80.0),
        ];
        let rows = analyze_sweep(&records).unwrap();
        let cost = rows.iter().find(|r| r.scope == "ALL" && r.policy == "cost-aware").unwrap();
        assert_eq!(cost.configurations, 1);
        assert!((cost.mean_delta_vs_fifo_pct + 20.0).abs() < 1e-9);
        assert_eq!(cost.best_makespan_wins, 1);
        assert_eq!(cost.win_rate_pct, 100.0);
    }

    #[test]
    fn analysis_rejects_empty_input_and_uses_nearest_rank_p95() {
        assert!(analyze_sweep(&[]).is_err());
        let values = [10.0, 20.0, 30.0, 40.0];
        assert_eq!(percentile(&values, 0.95), 40.0);
    }

    #[test]
    fn analysis_rejects_duplicate_policy_observations_per_configuration() {
        let records = vec![
            record("cpu", "fifo", 100.0),
            record("cpu", "FIFO", 90.0),
            record("cpu", "cost-aware", 80.0),
        ];
        assert!(analyze_sweep(&records).unwrap_err().contains("duplicate policy observation"));
    }

    #[test]
    fn analysis_rejects_invalid_makespans() {
        let records = vec![record("cpu", "fifo", f64::INFINITY)];
        assert!(analyze_sweep(&records).unwrap_err().contains("makespan"));
    }
}
