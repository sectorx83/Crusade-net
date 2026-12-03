# Recovery and Correctness

Recovery must preserve declared workload semantics. Retrying every failed task is unsafe when tasks have side effects or are not idempotent.

## Failure classes
Worker loss, process crash, network partition/timeout, device/runtime error, invalid output, coordinator interruption and storage failure.

## Retry classes
Every task must be classified as idempotent and retry-safe, deterministic and recomputable, checkpointable under a specified format, non-idempotent with explicit recovery logic, or non-retryable. Unknown behavior defaults to no automatic retry.

## Attempt identity
Each attempt receives a unique identifier. Outputs are committed only after the coordinator confirms that the attempt remains eligible to publish, preventing stale attempts from overwriting accepted results.

## Checkpoints
Record task identity, input versions, runtime/backend compatibility, state format and integrity metadata. Reject incompatible or corrupted checkpoints.

## Validation
Possible methods include schema validation, checksums, domain invariants, tolerance-based comparison and deterministic re-execution. A checksum detects accidental changes; it does not prove computational correctness.

## Required tests
Inject worker loss, delayed messages, duplicate delivery, coordinator restart, corrupted checkpoints, stale attempt completion and partial transfer. Verify output correctness and consistent task state.