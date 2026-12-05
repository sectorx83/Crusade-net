//! Deterministic discrete-event simulation for heterogeneous compute clusters.
pub mod analysis;
pub mod calibration;
pub mod engine;
pub mod metrics;
pub mod model;
pub mod scenarios;
pub mod scheduler;
pub mod sweep;

pub use engine::{simulate, SimulationError};
pub use metrics::SimulationReport;
pub use model::{Cluster, Link, Node, ResourceKind, Task};
pub use scheduler::SchedulingPolicy;
pub mod contract;
