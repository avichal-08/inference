use cuda_device::{DisjointSlice, cuda_module, kernel, thread};

#[cuda_module]
mod kernels {
    use super::*;

    /// launch in one dimension with three buffers of the same length.
    #[kernel]
    pub fn vector_add(left: &[f32], right: &[f32], mut output: DisjointSlice<f32>) {
        let index = thread::index_1d();

        if let Some(destination) = output.get_mut(index) {
            let i = index.get();
            *destination = left[i] + right[i];
        }
    }
}
