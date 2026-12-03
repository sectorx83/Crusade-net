//! Import and apply measured hardware calibration profiles.
//!
//! CSV rows (no header):
//! cpu,<node_id>,<reference_task_ms>,<measured_task_ms>
//! gpu,<node_id>,<reference_task_ms>,<measured_task_ms>
//! link,<from_node>,<to_node>,<bytes>,<elapsed_ms>,<measured_latency_ms>
use std::collections::HashSet;

use crate::model::Cluster;

#[derive(Clone, Debug)]
enum Measurement {
    Compute { node: String, resource: String, reference_ms: f64, measured_ms: f64 },
    Link { from: String, to: String, bytes: u64, elapsed_ms: f64, latency_ms: f64 },
}

#[derive(Clone, Debug, Default)]
pub struct CalibrationProfile {
    measurements: Vec<Measurement>,
}

impl CalibrationProfile {
    /// Parse a strict, headerless CSV profile. Blank lines and # comments are ignored.
    pub fn from_csv(input: &str) -> Result<Self, String> {
        let mut measurements = Vec::new();
        let mut targets = HashSet::new();
        for (line_idx, raw) in input.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            let fields: Vec<&str> = line.split(',').map(str::trim).collect();
            let line_no = line_idx + 1;
            let measurement = match fields.as_slice() {
                [resource, node, reference, measured] if *resource == "cpu" || *resource == "gpu" => {
                    let reference_ms = parse_positive(reference, line_no, "reference task time")?;
                    let measured_ms = parse_positive(measured, line_no, "measured task time")?;
                    Measurement::Compute {
                        node: nonempty(node, line_no, "node id")?,
                        resource: (*resource).to_owned(),
                        reference_ms,
                        measured_ms,
                    }
                }
                ["link", from, to, bytes, elapsed, latency] => {
                    let from = nonempty(from, line_no, "link source")?;
                    let to = nonempty(to, line_no, "link destination")?;
                    if from == to { return Err(format!("line {line_no}: link endpoints must differ")); }
                    let bytes = bytes.parse::<u64>().map_err(|_| format!("line {line_no}: bytes must be an unsigned integer"))?;
                    if bytes == 0 { return Err(format!("line {line_no}: bytes must be greater than zero")); }
                    let elapsed_ms = parse_positive(elapsed, line_no, "elapsed transfer time")?;
                    let latency_ms = parse_nonnegative(latency, line_no, "measured latency")?;
                    if elapsed_ms <= latency_ms {
                        return Err(format!("line {line_no}: elapsed transfer time must exceed latency"));
                    }
                    Measurement::Link { from, to, bytes, elapsed_ms, latency_ms }
                }
                _ => return Err(format!("line {line_no}: expected cpu/gpu node row (4 fields) or link row (6 fields)")),
            };
            let target_key = match &measurement {
                Measurement::Compute { node, resource, .. } => format!("{resource}:{node}"),
                Measurement::Link { from, to, .. } => format!("link:{from}:{to}"),
            };
            if !targets.insert(target_key.clone()) {
                return Err(format!("line {line_no}: duplicate calibration target {target_key}"));
            }
            measurements.push(measurement);
        }
        if measurements.is_empty() { return Err("calibration profile contains no measurements".to_owned()); }
        Ok(Self { measurements })
    }

    /// Apply measurements to matching node and directed-link entries in a cluster.
    /// Unmentioned hardware retains its existing model parameters.
    pub fn apply(&self, cluster: &mut Cluster) -> Result<(), String> {
        // Apply to a candidate copy so a late invalid row cannot leave the caller's
        // cluster partially calibrated.
        let mut candidate = cluster.clone();
        for measurement in &self.measurements {
            match measurement {
                Measurement::Compute { node, resource, reference_ms, measured_ms } => {
                    let target = candidate.nodes.iter_mut().find(|n| n.id == *node)
                        .ok_or_else(|| format!("calibration references unknown node {node}"))?;
                    let factor = reference_ms / measured_ms;
                    match resource.as_str() {
                        "cpu" if target.cpu_slots > 0 => target.cpu_speed *= factor,
                        "gpu" if target.gpu_slots > 0 => target.gpu_speed *= factor,
                        "cpu" => return Err(format!("node {node} has no CPU slots to calibrate")),
                        "gpu" => return Err(format!("node {node} has no GPU slots to calibrate")),
                        _ => unreachable!("parser restricts compute resource"),
                    }
                }
                Measurement::Link { from, to, bytes, elapsed_ms, latency_ms } => {
                    let target = candidate.links.iter_mut().find(|l| l.from == *from && l.to == *to)
                        .ok_or_else(|| format!("calibration references unknown directed link {from} -> {to}"))?;
                    target.latency_ms = *latency_ms;
                    target.bandwidth_bytes_per_ms = *bytes as f64 / (elapsed_ms - latency_ms);
                }
            }
        }
        candidate.validate()?;
        *cluster = candidate;
        Ok(())
    }

    pub fn measurement_count(&self) -> usize { self.measurements.len() }
}

fn nonempty(value: &str, line: usize, field: &str) -> Result<String, String> {
    if value.is_empty() { Err(format!("line {line}: {field} cannot be empty")) }
    else { Ok(value.to_owned()) }
}

fn parse_positive(value: &str, line: usize, field: &str) -> Result<f64, String> {
    let parsed = value.parse::<f64>().map_err(|_| format!("line {line}: invalid {field}"))?;
    if !parsed.is_finite() || parsed <= 0.0 {
        return Err(format!("line {line}: {field} must be positive and finite"));
    }
    Ok(parsed)
}

fn parse_nonnegative(value: &str, line: usize, field: &str) -> Result<f64, String> {
    let parsed = value.parse::<f64>().map_err(|_| format!("line {line}: invalid {field}"))?;
    if !parsed.is_finite() || parsed < 0.0 {
        return Err(format!("line {line}: {field} must be nonnegative and finite"));
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenarios::heterogeneous_pipeline;

    #[test]
    fn measured_samples_replace_normalized_node_and_link_parameters() {
        let profile = CalibrationProfile::from_csv(
            "cpu,node-a,100,50\ngpu,node-b,100,25\nlink,node-a,node-b,1000000,12,2"
        ).unwrap();
        assert_eq!(profile.measurement_count(), 3);
        let mut cluster = heterogeneous_pipeline();
        profile.apply(&mut cluster).unwrap();
        let a = cluster.nodes.iter().find(|n| n.id == "node-a").unwrap();
        let b = cluster.nodes.iter().find(|n| n.id == "node-b").unwrap();
        assert!((a.cpu_speed - 2.0).abs() < 1e-9);
        assert!((b.gpu_speed - 20.0).abs() < 1e-9);
        let link = cluster.links.iter().find(|l| l.from == "node-a" && l.to == "node-b").unwrap();
        assert!((link.bandwidth_bytes_per_ms - 100000.0).abs() < 1e-9);
        assert_eq!(link.latency_ms, 2.0);
    }

    #[test]
    fn invalid_samples_and_unknown_targets_are_rejected() {
        assert!(CalibrationProfile::from_csv("cpu,node-a,0,5").is_err());
        assert!(CalibrationProfile::from_csv("link,a,b,100,4,4").is_err());
        let unsupported = CalibrationProfile::from_csv("gpu,node-a,10,5").unwrap();
        assert!(unsupported.apply(&mut heterogeneous_pipeline()).is_err());
        let profile = CalibrationProfile::from_csv("cpu,missing,10,5").unwrap();
        assert!(profile.apply(&mut heterogeneous_pipeline()).is_err());
    }

    #[test]
    fn duplicate_targets_are_rejected() {
        assert!(CalibrationProfile::from_csv(
            "cpu,node-a,100,50\ncpu,node-a,100,40"
        ).unwrap_err().contains("duplicate calibration target"));
        assert!(CalibrationProfile::from_csv(
            "link,node-a,node-b,1000,5,1\nlink,node-a,node-b,2000,8,1"
        ).unwrap_err().contains("duplicate calibration target"));
    }

    #[test]
    fn failed_application_is_transactional() {
        let profile = CalibrationProfile::from_csv(
            "cpu,node-a,100,50\ncpu,missing-node,100,50"
        ).unwrap();
        let mut cluster = heterogeneous_pipeline();
        let before = cluster.nodes.iter().find(|n| n.id == "node-a").unwrap().cpu_speed;
        assert!(profile.apply(&mut cluster).is_err());
        let after = cluster.nodes.iter().find(|n| n.id == "node-a").unwrap().cpu_speed;
        assert_eq!(before, after);
    }

    #[test]
    fn comments_and_blank_lines_are_accepted() {
        let profile = CalibrationProfile::from_csv("# measured on test host\n\ncpu,node-a,10,5\n").unwrap();
        assert_eq!(profile.measurement_count(), 1);
    }
}
