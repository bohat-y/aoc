use std::fs;

fn fits(barcode: &[u8], lenght: usize) -> bool {
    for start in 0..lenght {
        let mut i = start;

        let mut color = b'?';

        while i < barcode.len() {
            let c = barcode[i];
            // print!("{} ", c as char);

            if c != b'?' {
                if color == b'?' {
                    color = c;
                } else if color != c {
                    return false;
                }
            }

            i += lenght;
        }
    }
    true
}

fn shortest(barcode: &[u8]) -> usize {
    for length in 1..barcode.len() {
        if fits(barcode, length) {
            return length;
        }
    }
    barcode.len()
}

fn main() {
    let input = fs::read_to_string("./input.txt").expect("err");

    let mut total = 0;

    for line in input.lines() {
        let barcode = line.trim();
        if barcode.is_empty() {
            continue;
        }

        total += shortest(barcode.as_bytes())
    }

    println!("Part 1: {total}");

    let mut giant_barcode: Vec<u8> = Vec::new();

    for line in input.lines() {
        giant_barcode.extend_from_slice(line.trim().as_bytes());
    }

    total = shortest(&giant_barcode);

    println!("Part 2: {total}");
}
