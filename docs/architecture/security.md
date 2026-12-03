# Security Architecture

## Threat model
Assume network traffic can be observed or modified, nodes can fail or behave maliciously, workload inputs can be hostile, credentials can leak and telemetry can be inaccurate.

## Trust boundaries
Browser-to-API, API-to-coordinator, coordinator-to-worker, worker-to-host/device driver, worker-to-storage, and tenant-to-tenant.

## Minimum controls before real workloads
- Strong authentication and scoped authorization.
- TLS for network communication.
- Short-lived worker credentials and rotation.
- Explicit node enrollment and revocation.
- Per-task resource and time limits.
- Workload sandboxing appropriate to the task.
- No arbitrary shell execution through the scheduler.
- Secret isolation from workload processes.
- Audit logs for control-plane actions.
- Input validation and bounded messages.
- Dependency and build provenance checks.
- Secure defaults for listeners and storage.

## Worker trust
A registered worker is not automatically trustworthy. Sensitive workloads may require trusted infrastructure, attestation or cryptographic verification, each with a defined threat model. Replicating tasks and comparing outputs detects some inconsistencies but does not prove correctness against colluding workers.

## Resource governance
Only use machines whose owners explicitly authorize participation. Provide resource limits, workload visibility, opt-out and shutdown procedures.

This document is a design baseline, not a security audit or production guarantee.