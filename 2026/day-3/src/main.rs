use std::fs;

fn is_tree(grid: &[&[u8]], r: isize, c: isize) -> bool {
    if r < 0 || c < 0 {
        return false;
    }
    grid.get(r as usize).and_then(|row| row.get(c as usize)) == Some(&b'#')
}

fn tree_points(grid: &[&[u8]]) -> Vec<(isize, isize)> {
    let mut points = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'#' {
                points.push((r as isize, c as isize));
            }
        }
    }
    points
}

/// Counts squares. With `allow_rotated = false`, only upright squares count.
fn count_squares(grid: &[&[u8]], points: &[(isize, isize)], allow_rotated: bool) -> usize {
    let mut count = 0;

    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let (r1, c1) = points[i]; // A
            let (r2, c2) = points[j]; // B

            let dr = r2 - r1; // down from A to B
            let dc = c2 - c1; // right from A to B

            if dc <= 0 {
                continue; // count each square from one side only
            }
            if !allow_rotated && dr != 0 {
                continue; // part one: the side must be flat
            }

            // turn 90°: walk down dc and left dr from both A and B
            if is_tree(grid, r1 + dc, c1 - dr) && is_tree(grid, r2 + dc, c2 - dr) {
                count += 1;
            }
        }
    }

    count
}

fn part_one(grid: &[&[u8]], points: &[(isize, isize)]) -> usize {
    count_squares(grid, points, false)
}

fn part_two(grid: &[&[u8]], points: &[(isize, isize)]) -> usize {
    count_squares(grid, points, true)
}

fn main() {
    let input = fs::read_to_string("./input.txt").expect("failed to read input");

    let grid: Vec<&[u8]> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.as_bytes())
        .collect();

    let points = tree_points(&grid);

    println!("Part 1: {}", part_one(&grid, &points));
    println!("Part 2: {}", part_two(&grid, &points));
}
