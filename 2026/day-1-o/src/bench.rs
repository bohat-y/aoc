use std::hint::black_box;
use std::time::{Duration, Instant};

use super::{Counter, Counts, Input, count_ids_into, rank, solve};

const BATCHES: usize = 21;
const ITERATIONS: u32 = 256;

fn median_per_call(mut run: impl FnMut()) -> Duration {
    for _ in 0..ITERATIONS {
        run();
    }

    let mut samples = [Duration::ZERO; BATCHES];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..ITERATIONS {
            run();
        }
        *sample = start.elapsed() / ITERATIONS;
    }
    samples.sort_unstable();
    samples[BATCHES / 2]
}

pub(super) fn run<C: Counter>(input: Input<'_>) {
    let mut counts = Counts::<C>::new();
    count_ids_into(input, &mut counts);
    let count_time = median_per_call(|| {
        let mut counts = Counts::<C>::new();
        count_ids_into(black_box(input), &mut counts);
        black_box(&counts);
    });
    let rank_time = median_per_call(|| {
        black_box(rank(black_box(&counts)));
    });
    let solve_time = median_per_call(|| {
        black_box(solve::<C>(black_box(input)));
    });

    println!("Median per call ({BATCHES} batches of {ITERATIONS} calls)");
    match input {
        Input::Decoded { .. } => println!("Count predecoded IDs: {count_time:?}"),
        Input::Text(_) => println!("Parse and count: {count_time:?}"),
    }
    println!("Rank:            {rank_time:?}");
    println!("Full solve:      {solve_time:?}");
}
