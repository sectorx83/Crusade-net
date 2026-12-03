# Data and Memory Fabric

## Purpose
Coordinate input, intermediate and output data across workers and accelerator memory without hiding transfer cost or weakening correctness.

## Data object metadata
Each object should record an immutable identifier, schema/format version, size, integrity digest, access policy, version, replicas/locations and retention policy.

## Data categories
- Immutable input: cacheable when authorization permits.
- Intermediate output: linked to producing task and attempt.
- Partitioned data: requires partition and ownership rules.
- Mutable shared state: requires an explicit consistency model.
- Checkpoints: tied to task, runtime and state-format versions.

## Placement
Consider compute locality, storage capacity, network cost, replication cost, privacy and retention. Replication consumes bandwidth and storage and introduces version-management work.

## Consistency
The initial design should prefer immutable inputs and outputs. Mutable shared state is excluded from the first prototype. Future shared-state support must specify a precise consistency contract.

## Security
Data access is authorized independently of scheduling. Transport encryption, at-rest protection, tenant isolation and deletion semantics must be defined before multi-user production use.