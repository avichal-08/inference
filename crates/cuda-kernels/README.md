# Week 1 CUDA vector addition

Use a remote Linux environment with an NVIDIA GPU for this lab. Check the driver, toolkit, Rust pin, and Clang requirements in the [cuda-oxide release and setup docs](https://github.com/NVIDIA/cuda-rust/tree/cuda-oxide/v0.4.0/cuda-oxide) before starting a session.

## Start with free GPU access

- **Lightning AI Studio** is the terminal-based option. Check the welcome credit balance, install the Rust build dependencies in the free CPU Studio where possible, then switch to a T4 or L4 for GPU verification. End the GPU session when the runs finish. [Studio setup](https://code.lightning.ai/docs/platform/build/ai-studio/) · [Credit and pricing details](https://studio.lightning.ai/pricing/)
- **Google Colab or Kaggle** are notebook-based options when a T4 is available. Run the shell commands in a Bash cell using `%%bash`. Free Colab runs through the notebook UI and prohibits SSH access. Check `nvidia-smi` for the GPU and driver and `nvcc --version` for the installed toolkit. CUDA 13 targets Turing and newer GPUs, so choose a T4 or newer for this pinned lab. [Colab FAQ](https://research.google.com/colaboratory/faq.html) · [Kaggle Notebooks](https://www.kaggle.com/docs/notebooks) · [CUDA 13 architecture support](https://developer.nvidia.com/blog/navigating-gpu-architecture-support-a-guide-for-nvidia-cuda-developers/)

## Run a known-good kernel

Run these commands on the remote host, using the provider's terminal or notebook interface.

```sh
nvidia-smi
nvcc --version
git clone --branch cuda-oxide/v0.4.0 --depth 1 https://github.com/NVIDIA/cuda-rust.git
cd cuda-rust/cuda-oxide
cargo oxide doctor
cargo oxide run vecadd
cargo oxide sanitize vecadd --tool memcheck
```

The upstream checkout supplies the toolchain pin and Cargo alias. If the doctor reports a missing dependency, follow the pinned release's setup guide for the remote image and rerun the example before changing any kernel code.

## Adapt the vector-add example

Use the upstream example's host setup for the first trial. Use the device function in [the lab snippet](vector_add.rs) as a reference while adapting the example. Reuse the [CPU implementation](../cpu-kernels/src/lib.rs) to check the returned output. Test lengths **1, 256, and 1,025** with inputs `left[i] = i` and `right[i] = -2 * i`. Every valid output should be `-i`.

For the launch calculation, assume 256 threads per block. Work out the block count, global index of the last active thread, and how many threads skip the write. Confirm the actual block size used by the example before comparing it with your calculation.

After validating output, run memcheck on the adapted example. For timing, warm up first. Measure the launch with CUDA events on the same stream and wait for the stop event. Separately time a round trip that begins before the input copies and ends after the output copy completes. Use the small correctness cases first, then pick a larger buffer for timing. Record which allocations, initialization, and transfers each measurement includes.

[CUDA Programming Guide](https://docs.nvidia.com/cuda/cuda-programming-guide/) · [Compute Sanitizer](https://docs.nvidia.com/compute-sanitizer/ComputeSanitizer/)
