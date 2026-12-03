# Host benchmark utility

crusade-host-bench is a local measurement tool. It measures a fixed single-thread CPU integer kernel and an optional directed TCP transfer between two actual hosts. It does not benchmark a production Crusade-net runtime; that runtime and its worker services are not implemented yet.

## Build

    cargo build --release -p crusade-net-simulator --bin host-bench

## CPU measurement

Run on each host. Use the same binary version, iteration count, warm-up count and sample count for all hosts.

    cargo run --release -p crusade-net-simulator --bin host-bench -- \
      --node-id node-a --reference-cpu-ms 100 \
      --iterations 20000000 --warmups 2 --samples 9 \
      > node-a-calibration.csv

The tool emits a calibration-compatible CPU row to stdout and host metadata plus mean, median, population standard deviation and nearest-rank p95 to stderr. The CPU kernel is a deterministic, single-thread integer-mixing workload; it is not a general CPU benchmark and does not characterize memory bandwidth, vector performance, floating-point throughput or all application workloads.

--reference-cpu-ms must be the reference duration (in milliseconds) of the corresponding simulator task class. The default 100 ms is only a convenient starting value; select and document a representative task duration rather than treating the default as universal.

## Directed network measurement

On the destination host:

    cargo run --release -p crusade-net-simulator --bin host-bench -- --listen 0.0.0.0:9109

On the source host, use the destination's reachable address:

    cargo run --release -p crusade-net-simulator --bin host-bench -- \
      --node-id node-a --reference-cpu-ms 100 \
      --connect 192.0.2.20:9109 --from-node node-a --to-node node-b \
      --bytes 67108864 --samples 9 \
      > node-a-to-node-b-calibration.csv

The TCP test performs ten small request/response latency samples and repeated payload transfers. It emits a link,from,to,bytes,elapsed_ms,latency_ms row compatible with the simulator calibration importer. Run it in both directions because links may be asymmetric. Use a private trusted network and configure firewall access deliberately.

The listener accepts one connection at a time. This is a simple TCP stream throughput probe, not a packet-level network benchmark. It does not measure loss, jitter distributions, congestion under competing flows, routing changes or multi-hop paths.

## Applying calibration

Combine measured CPU and link rows into one headerless file. The simulator currently calibrates the built-in reference-pipeline topology, so node IDs and directed link endpoints must match that topology.

    cargo run -p crusade-net-simulator -- --calibrate calibration.csv

Calibration currently consumes the CPU median and one median transfer/latency pair. Preserve stderr statistics and machine metadata with experiment records; do not discard raw samples. GPU rows are not generated: GPU calibration remains unsupported until a real GPU execution backend and validated device workload exist.

## Reproducibility checklist

Record the git commit, Rust compiler version (rustc --version), OS/kernel, CPU model, power/performance mode, thermal state, logical CPU count, network interface/link speed, peer identity, payload size, iteration count, warm-ups and all raw samples. Avoid unrelated load during measurements. Repeat at different times and on the actual workload path. CI compiles and tests the harness but intentionally does not assert absolute performance numbers.
