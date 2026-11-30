# Week 1 vector addition and locality

## CPU experiment

Run `cargo run --release -p cpu-kernels --example memory_scan`. The sequential and strided loops each visit every element once and check the same sum. The benchmark allocates a 128 MiB buffer outside the timed region, alternates loop order across trials, and prints median times.

- CPU and Rust version
- Prediction and reason
- Sequential median in milliseconds
- Strided median in milliseconds
- Observation and one follow-up experiment

### First run on my laptop

Ubuntu WSL, Rust 2024 release build, 33,554,432 elements, and seven trials per scan. Both scans produced a checksum of 17,112,654,768.

| Access pattern | Median time |
| --- | ---: |
| Sequential | 78.563 ms |
| Stride of 64 elements | 1,276.047 ms |

The strided scan took about 16.2 times as long in this run. For the next run, try strides of 1, 16, and 64 elements and predict how they will affect the median.

## GPU experiment

Run the [CUDA lab](../crates/cuda-kernels/README.md) and record the GPU, driver, CUDA toolkit, and cuda-oxide revision. Check all three lengths against the CPU reference.

- Launch configuration and the number of extra threads at length 1,025
- Correctness and memcheck results
- Warmed-up CUDA-event time, input length, and iteration count
- Transfer-inclusive time for the same length
- What changed when the input was larger
