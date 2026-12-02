use std::fs;

fn steps(current: usize, target: usize, n: usize) -> usize {
    if target > current {
        target - current
    } else {
        target + n - current
    }
}

fn farthest_color(current: usize, counts: &[usize], n: usize) -> Option<usize> {
    let mut best_color = None;
    let mut best_steps = 0;

    for color in 0..n {
        if counts[color] == 0 {
            continue;
        }

        let s = steps(current, color, n);
        if s > best_steps {
            best_color = Some(color);
            best_steps = s;
        }
    }

    best_color
}

fn main() {
    let input = fs::read_to_string("./input.txt").expect("err");

    let waypoints = b"roygbv";
    let n = waypoints.len();

    let mut current = 0; // start at red
    let mut distance = 0;

    let mut color_count = [0usize; 6];

    for instruction in input.trim().bytes() {
        let target = waypoints
            .iter()
            .position(|&c| c == instruction)
            .expect("err");

        color_count[target] += 1;

        distance += steps(current, target, n);
        current = target;
    }
    let original_distance = distance;

    current = 0; // the rearranged program also starts at red
    distance = 0;
    while let Some(target) = farthest_color(current, &color_count, n) {
        distance += steps(current, target, n);
        color_count[target] -= 1;
        current = target;
    }

    println!("Part  Distance");
    println!("   1  {original_distance:>8}");
    println!("   2  {distance:>8}");
}
