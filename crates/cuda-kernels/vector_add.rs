//! Device function for adapting the upstream cuda-oxide vector-add example.

use cuda_device::{DisjointSlice, cuda_module, kernel, thread};

#[cuda_module]
mod kernels {
    use super::*;

    /// Launch with 1D indexing and equal lengths for all three buffers.
    #[kernel]
    pub fn vector_add(left: &[f32], right: &[f32], mut output: DisjointSlice<f32>) {
        let index = thread::index_1d();

        // The final block can have threads whose indices exceed the output size.
        if let Some(destination) = output.get_mut(index) {
            let i = index.get();
            *destination = left[i] + right[i];
        }
    }
}
