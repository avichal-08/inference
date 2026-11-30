/// Adds matching elements and writes into a caller-provided output buffer.
///
/// Panics if the three slice lengths differ.
pub fn vector_add(left: &[f32], right: &[f32], output: &mut [f32]) {
    assert_eq!(left.len(), right.len(), "input lengths must match");
    assert_eq!(left.len(), output.len(), "output length must match");

    for ((left_value, right_value), destination) in left.iter().zip(right).zip(output) {
        *destination = left_value + right_value;
    }
}

#[cfg(test)]
mod tests {
    use super::vector_add;

    #[test]
    fn adds_all_elements_for_first_lab_sizes() {
        for length in [0, 1, 256, 1_025] {
            let left: Vec<_> = (0..length).map(|index| index as f32).collect();
            let right: Vec<_> = (0..length).map(|index| -2.0 * index as f32).collect();
            let mut output = vec![f32::NAN; length];

            vector_add(&left, &right, &mut output);

            let expected: Vec<_> = (0..length).map(|index| -(index as f32)).collect();
            assert_eq!(output, expected);
        }
    }

    #[test]
    #[should_panic(expected = "input lengths must match")]
    fn rejects_mismatched_inputs() {
        vector_add(&[1.0], &[], &mut [0.0]);
    }

    #[test]
    #[should_panic(expected = "output length must match")]
    fn rejects_mismatched_output() {
        vector_add(&[1.0], &[2.0], &mut []);
    }
}
