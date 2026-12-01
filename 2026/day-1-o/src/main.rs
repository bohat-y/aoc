mod bench;

use std::collections::HashMap;
use std::fs;
use std::time::Instant;

const BATCH_SIZE: usize = 48;
const _: () = assert!(BATCH_SIZE.is_multiple_of(4));
const DENSE_IDS: usize = 1024;
const _: () = assert!(DENSE_IDS >= 1000 && DENSE_IDS.is_power_of_two());

#[derive(Clone, Copy)]
enum Input<'a> {
    Decoded {
        compact: &'a [u16],
        other: &'a [i64],
    },
    Text(&'a str),
}

const BUILT_INPUT: Input<'static> = include!(concat!(env!("OUT_DIR"), "/ids.rs"));

impl Input<'_> {
    fn count_bound(self) -> usize {
        match self {
            Self::Decoded { compact, other } => compact.len() + other.len(),
            Self::Text(text) => text.len(),
        }
    }
}

trait Counter: Ord + Copy + From<u8> + std::ops::AddAssign {
    const MAX: Self;
    fn wrapping_sub_one(self) -> Self;
}
impl Counter for u16 {
    const MAX: Self = u16::MAX;

    fn wrapping_sub_one(self) -> Self {
        self.wrapping_sub(1)
    }
}
impl Counter for usize {
    const MAX: Self = usize::MAX;

    fn wrapping_sub_one(self) -> Self {
        self.wrapping_sub(1)
    }
}

struct Counts<C> {
    by_id: [C; DENSE_IDS],
    other: HashMap<i64, C>,
}

impl<C: Counter> Counts<C> {
    fn new() -> Self {
        Self {
            by_id: [C::from(0); DENSE_IDS],
            other: HashMap::new(),
        }
    }

    #[inline(always)]
    fn add_batch(&mut self, ids: [u16; BATCH_SIZE]) {
        // Move four 16-bit SIMD lanes into one integer register for the counter updates.
        for group in ids.as_chunks::<4>().0 {
            let [first, second, third, fourth] = group.map(u64::from);
            let packed = first | (second << 16) | (third << 32) | (fourth << 48);
            for shift in [0, 16, 32, 48] {
                let index = ((packed >> shift) as usize) & (DENSE_IDS - 1);
                self.by_id[index] += C::from(1);
            }
        }
    }

    fn add_id(&mut self, id: i64) {
        if (0..DENSE_IDS as i64).contains(&id) {
            self.by_id[id as usize] += C::from(1);
        } else {
            *self.other.entry(id).or_insert(C::from(0)) += C::from(1);
        }
    }
}

#[inline]
fn decode_record([hundreds, tens, ones, end]: [u8; 4]) -> (u16, bool) {
    let hundreds = hundreds.wrapping_sub(b'0');
    let tens = tens.wrapping_sub(b'0');
    let ones = ones.wrapping_sub(b'0');
    let valid = (hundreds < 10) & (tens < 10) & (ones < 10) & (end == b'\n');
    let last_two = tens.wrapping_mul(10).wrapping_add(ones);
    let id = u16::from(hundreds) * 100 + u16::from(last_two);
    (id, valid)
}

#[inline(always)]
fn decode_batch(block: &[[u8; 4]; BATCH_SIZE]) -> ([u16; BATCH_SIZE], bool) {
    let mut valid = true;
    // Index the source block directly so ARM64 can deinterleave bytes while loading.
    let ids = std::array::from_fn(|i| {
        let (id, is_record) = decode_record(block[i]);
        valid &= is_record;
        id
    });
    (ids, valid)
}

fn count_text_into<C: Counter>(input: &str, counts: &mut Counts<C>) {
    let (records, _) = input.as_bytes().as_chunks::<4>();
    let (blocks, _) = records.as_chunks::<BATCH_SIZE>();
    let mut consumed = 0;
    let (pairs, _) = blocks.as_chunks::<2>();
    for [first, second] in pairs {
        let (first_ids, first_valid) = decode_batch(first);
        let (second_ids, second_valid) = decode_batch(second);
        // Count neither batch until both validate, so fallback starts at the same byte.
        if !(first_valid & second_valid) {
            break;
        }
        counts.add_batch(first_ids);
        counts.add_batch(second_ids);
        consumed += size_of_val(first) + size_of_val(second);
    }

    if let Some(block) = blocks.get(consumed / (4 * BATCH_SIZE)) {
        let (ids, valid) = decode_batch(block);
        if valid {
            counts.add_batch(ids);
            consumed += size_of_val(block);
        }
    }

    for record in &records[consumed / 4..] {
        let (id, valid) = decode_record(*record);
        if !valid {
            break;
        }
        counts.by_id[usize::from(id) & (DENSE_IDS - 1)] += C::from(1);
        consumed += record.len();
    }

    for line in input[consumed..].lines() {
        if let Ok(n) = line.trim().parse::<i64>() {
            counts.add_id(n);
        }
    }
}

fn count_ids_into<C: Counter>(input: Input<'_>, counts: &mut Counts<C>) {
    match input {
        Input::Decoded { compact, other } => {
            let (batches, tail) = compact.as_chunks::<BATCH_SIZE>();
            for batch in batches {
                counts.add_batch(*batch);
            }
            for &id in tail {
                counts.by_id[usize::from(id) & (DENSE_IDS - 1)] += C::from(1);
            }
            for &id in other {
                counts.add_id(id);
            }
        }
        Input::Text(text) => count_text_into(text, counts),
    }
}

#[inline]
fn insert_ranked<C: Copy>(
    ranked: &mut [(i64, C); 3],
    entry: (i64, C),
    precedes: impl Fn(C, C) -> bool,
) {
    if !precedes(entry.1, ranked[2].1) {
        return;
    }
    if precedes(entry.1, ranked[0].1) {
        *ranked = [entry, ranked[0], ranked[1]];
    } else if precedes(entry.1, ranked[1].1) {
        *ranked = [ranked[0], entry, ranked[1]];
    } else {
        ranked[2] = entry;
    }
}

fn rank<C: Counter>(counts: &Counts<C>) -> (i64, i64) {
    // Empty slots contribute 1 to the product when fewer than three IDs appear.
    let mut highest = [(1_i64, C::from(0)); 3];
    let mut lowest = [(1_i64, C::MAX); 3];

    let (groups, _) = counts.by_id.as_chunks::<16>();
    // Visit larger IDs first so a tie at the high cutoff can be skipped.
    for (index, group) in groups.iter().enumerate().rev() {
        let cutoff = highest[2].1;
        let maximum = group.iter().copied().fold(C::from(0), C::max);
        if maximum <= cutoff {
            continue;
        }
        for (offset, &count) in group.iter().enumerate().rev() {
            let id = (index * group.len() + offset) as i64;
            insert_ranked(&mut highest, (id, count), |count, cutoff| count > cutoff);
        }
    }
    for (index, group) in groups.iter().enumerate() {
        let cutoff = lowest[2].1;
        // Subtracting one sends unused slots to MAX and keeps positive counts in order.
        let minimum = group
            .iter()
            .copied()
            .map(C::wrapping_sub_one)
            .fold(C::MAX, C::min);
        if minimum >= cutoff.wrapping_sub_one() {
            continue;
        }
        for (offset, &count) in group.iter().enumerate() {
            if count > C::from(0) {
                let id = (index * group.len() + offset) as i64;
                insert_ranked(&mut lowest, (id, count), |count, cutoff| count < cutoff);
            }
        }
    }
    for (&id, &count) in &counts.other {
        insert_ranked(&mut highest, (id, count), |count, cutoff| count >= cutoff);
        insert_ranked(&mut lowest, (id, count), |count, cutoff| count < cutoff);
    }

    // Part 1: Multiply the three most common IDs.
    let output_1: i64 = highest.into_iter().map(|(id, _)| id).product();

    // Part 2: Multiply the three least common IDs.
    let output_2: i64 = lowest.into_iter().map(|(id, _)| id).product();

    (output_1, output_2)
}

fn solve<C: Counter>(input: Input<'_>) -> (i64, i64) {
    let mut counts = Counts::<C>::new();
    count_ids_into(input, &mut counts);
    rank(&counts)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let mut benchmark = false;
    let mut path = None;
    while let Some(arg) = args.next() {
        if arg == "--bench" {
            benchmark = true;
        } else if arg == "--input" && path.is_none() {
            path = Some(args.next().ok_or("--input requires a path")?);
        } else {
            return Err("usage: day-1-o [--bench] [--input <path>]".into());
        }
    }

    let text = path.map(fs::read_to_string).transpose()?;
    let input = text.as_deref().map(Input::Text).unwrap_or(BUILT_INPUT);
    // MAX is reserved for an empty slot in the least-frequent ranking.
    if input.count_bound() < usize::from(u16::MAX) {
        run::<u16>(input, benchmark);
    } else {
        run::<usize>(input, benchmark);
    }
    Ok(())
}

fn run<C: Counter>(input: Input<'_>, benchmark: bool) {
    if benchmark {
        bench::run::<C>(input);
        return;
    }

    let start = Instant::now();
    let (output_1, output_2) = solve::<C>(input);
    let elapsed = start.elapsed();
    println!("{:}", output_1);
    println!("{:}", output_2);
    eprintln!("Solve time: {elapsed:?}");
}

#[cfg(test)]
mod tests {
    use super::{BATCH_SIZE, BUILT_INPUT, Counts, Input, count_ids_into, count_text_into, solve};

    #[test]
    fn built_input_uses_predecoded_ids_and_matches_the_text_counts() {
        let mut decoded = Counts::<usize>::new();
        let mut text = Counts::<usize>::new();
        count_ids_into(BUILT_INPUT, &mut decoded);
        count_text_into(include_str!("../input.txt"), &mut text);
        assert_eq!(decoded.by_id, text.by_id);
        assert_eq!(decoded.other, text.other);
    }

    #[test]
    fn counts_all_four_packed_ids() {
        let mut counts = Counts::<u16>::new();
        let ids = std::array::from_fn(|i| [0, 255, 512, 999][i % 4]);
        counts.add_batch(ids);
        for id in [0, 255, 512, 999] {
            assert_eq!(usize::from(counts.by_id[id]), BATCH_SIZE / 4);
        }
    }

    #[test]
    fn ranks_ties_across_groups_and_the_fallback_map() {
        let input = "031\n016\n015\n017\n-7\n";
        // All counts tie. The fallback ID is visited after the dense IDs.
        let expected = (-7 * 31 * 17, 15 * 16 * 17);
        assert_eq!(solve::<u16>(Input::Text(input)), expected);
        assert_eq!(solve::<usize>(Input::Text(input)), expected);
        let decoded = Input::Decoded {
            compact: &[31, 16, 15, 17],
            other: &[-7],
        };
        assert_eq!(solve::<u16>(decoded), expected);
    }

    #[test]
    fn counts_each_record_once_across_a_format_change() {
        for prefix_len in 0..=192 {
            let input = format!(
                "{}é\n -7 \r\n{}456",
                "123\n".repeat(prefix_len),
                "456\n".repeat(96)
            );
            let mut counts = Counts::<u16>::new();
            count_text_into(&input, &mut counts);
            assert_eq!(usize::from(counts.by_id[123]), prefix_len);
            assert_eq!(counts.by_id[456], 97);
            assert_eq!(
                usize::from(counts.by_id.iter().sum::<u16>()),
                prefix_len + 97
            );
            assert_eq!(counts.other.get(&-7), Some(&1));
        }
    }
}
