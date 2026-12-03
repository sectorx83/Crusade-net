# Rust components

This directory will contain independently testable Rust components with narrow responsibilities and explicit interfaces.

- `crusade-core/` — shared domain types and invariants.
- `coordinator/` — experiment and task lifecycle coordination.
- `compiler/` — workload validation and graph preparation.
- `scheduler/` — production resource selection and placement policies.
- `worker/` — backend-host execution service.
- `data-plane/` — object metadata and transfer coordination.
- `telemetry/` — metrics, traces and event models.
- `backend-api/` — execution backend interface.
- `cpu-backend/`, `gpu-backend/` — hardware-specific adapters.

Phase One currently implements the simulation model in the `simulator` workspace crate. Production runtime crates remain planned.
