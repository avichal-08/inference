use std::hint::black_box;
use std::time::{Duration, Instant};

const ELEMENTS: usize = 32 * 1024 * 1024;
const STRIDE: usize = 64;
const REPEATS: usize = 7;

fn sequential(data: &[u32]) -> u64 {
    data.iter().map(|&value| u64::from(value)).sum()
}

fn strided(data: &[u32]) -> u64 {
    let mut total = 0;
    for offset in 0..STRIDE {
        for &value in data.iter().skip(offset).step_by(STRIDE) {
            total += u64::from(value);
        }
    }
    total
}

fn measure(scan: fn(&[u32]) -> u64, data: &[u32]) -> (u64, Duration) {
    let start = Instant::now();
    let checksum = black_box(scan(black_box(data)));
    (checksum, start.elapsed())
}

fn main() {
    let data: Vec<_> = (0..ELEMENTS).map(|index| (index % 1_021) as u32).collect();
    let expected = sequential(&data);
    assert_eq!(strided(&data), expected);

    let mut sequential_times = Vec::with_capacity(REPEATS);
    let mut strided_times = Vec::with_capacity(REPEATS);
    let scans = [sequential as fn(&[u32]) -> u64, strided];

    for trial in 0..REPEATS {
        for offset in 0..scans.len() {
            let index = (trial + offset) % scans.len();
            let (checksum, elapsed) = measure(scans[index], &data);
            assert_eq!(checksum, expected);
            if index == 0 {
                sequential_times.push(elapsed);
            } else {
                strided_times.push(elapsed);
            }
        }
    }

    sequential_times.sort_unstable();
    strided_times.sort_unstable();
    let bytes = data.len() * size_of::<u32>();
    println!(
        "elements={ELEMENTS}, bytes={bytes}, stride_elements={STRIDE}, trials={REPEATS}, checksum={expected}"
    );
    println!(
        "sequential_ms={:.3}, strided_ms={:.3}",
        sequential_times[REPEATS / 2].as_secs_f64() * 1_000.0,
        strided_times[REPEATS / 2].as_secs_f64() * 1_000.0
    );
}
