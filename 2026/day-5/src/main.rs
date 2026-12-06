use std::collections::HashSet;

enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(char, char),
    Oct,
    Bkspc,
}

fn press(value: u64, button: &Button) -> u64 {
    match button {
        Button::Append(a) => {
            if value == 0 {
                *a
            } else {
                format!("{value}{a}").parse().unwrap()
            }
        }
        Button::Mul(a) => value * a,
        Button::Div(a) => value / a,
        Button::Replace(a, b) => {
            let text: String = value
                .to_string()
                .chars()
                .map(|c| if c == *a { *b } else { c })
                .collect();

            text.parse().unwrap()
        }
        Button::Oct => format!("{value:o}").parse().unwrap(),
        Button::Bkspc => value / 10,
    }
}

fn press_limited(value: u64, button: &Button) -> u64 {
    let next = press(value, button);

    if next > 9999 { value } else { next }
}

fn part_one(buttons: &[Button]) -> u64 {
    let mut reachable = HashSet::from([0]);

    for _ in 0..3 {
        let mut next = HashSet::new();

        for &value in &reachable {
            for button in buttons {
                next.insert(press(value, button));
            }
        }

        reachable.extend(next);
    }

    reachable.iter().sum()
}

fn part_two(buttons: &[Button]) -> u64 {
    let mut visited = HashSet::from([0]);
    let mut stack = vec![0];

    while let Some(value) = stack.pop() {
        for button in buttons {
            let next = press_limited(value, button);

            if visited.insert(next) {
                stack.push(next);
            }
        }
    }

    visited.iter().sum()
}

fn main() {
    let buttons = [
        Button::Oct,
        Button::Replace('0', '7'),
        Button::Replace('1', '9'),
        Button::Bkspc,
        Button::Mul(9),
        Button::Div(2),
        Button::Append(4),
        Button::Append(9),
        Button::Mul(8),
    ];

    // Test individual buttons
    assert_eq!(press(9, &Button::Oct), 11);
    assert_eq!(press(101, &Button::Replace('0', '7')), 171);
    assert_eq!(press(121, &Button::Replace('1', '9')), 929);
    assert_eq!(press(123, &Button::Bkspc), 12);
    assert_eq!(press(4, &Button::Mul(9)), 36);
    assert_eq!(press(9, &Button::Div(2)), 4);
    assert_eq!(press(9, &Button::Append(4)), 94);
    assert_eq!(press(4, &Button::Append(9)), 49);
    assert_eq!(press(9, &Button::Mul(8)), 72);

    // Test four-digit display restriction
    assert_eq!(press_limited(999, &Button::Append(4)), 9994);
    assert_eq!(press_limited(9999, &Button::Append(4)), 9999);
    assert_eq!(press_limited(9999, &Button::Mul(9)), 9999);
    assert_eq!(press_limited(512, &Button::Oct), 1000);
    assert_eq!(press_limited(4096, &Button::Oct), 4096);

    // Solve both parts
    let answer_one = part_one(&buttons);
    let answer_two = part_two(&buttons);

    // Verify answers
    assert_eq!(answer_one, 29_137);
    assert_eq!(answer_two, 39_690_633);

    println!("All tests passed!");
    println!("Part one: {answer_one}");
    println!("Part two: {answer_two}");
}
