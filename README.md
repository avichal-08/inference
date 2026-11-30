# Inference Lab

A Rust-first learning project for GPU kernels and LLM inference. The labs start with CPU reference implementations and computer architecture, then use the same operations to learn CUDA and reason about performance.

The repository currently contains the first lab. CPU vector addition and the memory-access experiment run locally. The CUDA lab includes a device-code example and instructions for adapting the upstream host launcher. Its first GPU run is pending.

## Quick start

Install a Rust toolchain that supports the 2024 edition and a native linker. Linux or Ubuntu WSL works for the CPU labs, which require no GPU or CUDA toolkit. Run these commands from the repository root.

```sh
cargo test --workspace --offline
cargo run --offline --release -p cpu-kernels --example memory_scan
```

The test suite covers empty and uneven input lengths and rejects mismatched buffers. The memory experiment visits the same elements in sequential and strided order, checks that both sums match, and prints the median time across seven trials. Treat the timings as measurements of your host and configuration.

## Where to read the code

| Start here | What to look for |
| --- | --- |
| [CPU vector addition](crates/cpu-kernels/src/lib.rs) | A slice-based implementation and tests for correctness and length checks. |
| [Memory scan](crates/cpu-kernels/examples/memory_scan.rs) | How access order changes the time to scan a buffer while keeping the data and checksum fixed. |
| [CUDA vector-add lab](crates/cuda-kernels/README.md) and [device function](crates/cuda-kernels/vector_add.rs) | How Rust code maps an element to a GPU thread and guards the partial block. The lab lists toolchain requirements and free GPU options. |
| [Week-one experiment](experiments/week-01.md) | Reproduction commands, an example CPU result, and the measurements to collect on a GPU. |

## Follow the labs

1. Read the CPU vector-add implementation, then run the tests. Work out the expected output for a few inputs by hand.
2. Predict what changing the memory scan's stride from 64 to 16 elements will do. Rerun the release build and compare results.
3. Run the pinned upstream CUDA example on a compatible Linux NVIDIA host. Adapt its launcher with the device function and compare outputs for lengths 1, 256, and 1,025 against the CPU reference.
4. Record the GPU, toolchain, input shape, and launch configuration. Compare kernel-only time with transfer-inclusive time after checking correctness.

Later labs build toward a small Rust inference engine and a Go load generator. Each lab starts with a correctness check and records enough setup detail to reproduce the measurements.
