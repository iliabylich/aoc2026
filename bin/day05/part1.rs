use std::collections::{HashSet, VecDeque};

fn main() {
    // [*5] [oct] [7] [0->9] [bksp] [8] [1->9] [/3] [*6]
    let buttons = [
        Button::MultiplyBy(5),
        Button::ReplaceWithOctal,
        Button::Append(7),
        Button::ReplaceChar { from: '0', to: '9' },
        Button::Backspace,
        Button::Append(8),
        Button::ReplaceChar { from: '1', to: '9' },
        Button::DivideBy(3),
        Button::MultiplyBy(6),
    ];

    println!("{}", solve(&buttons))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Append(u64),
    MultiplyBy(u64),
    DivideBy(u64),
    ReplaceChar { from: char, to: char },
    ReplaceWithOctal,
    Backspace,
}

impl Button {
    fn press(self, number: u64) -> u64 {
        match self {
            Button::Append(a) => format!("{number}{a}").parse().unwrap(),
            Button::MultiplyBy(a) => number.checked_mul(a).unwrap(),
            Button::DivideBy(a) => number.checked_div(a).unwrap(),
            Button::ReplaceChar { from, to } => number
                .to_string()
                .replace(from, &format!("{to}"))
                .parse()
                .unwrap(),
            Button::ReplaceWithOctal => format!("{number:o}").parse().unwrap(),
            Button::Backspace => {
                let mut chars = number.to_string().chars().collect::<Vec<_>>();
                chars.pop();
                if chars.is_empty() {
                    chars.push('0');
                }
                chars.into_iter().collect::<String>().parse().unwrap()
            }
        }
    }
}

#[test]
fn test_button_press() {
    assert_eq!(Button::Append(3).press(0), 3);
    assert_eq!(Button::Append(3).press(3), 33);

    assert_eq!(Button::MultiplyBy(11).press(0), 0);
    assert_eq!(Button::MultiplyBy(11).press(123), 1353);

    assert_eq!(Button::DivideBy(7).press(118), 16);
    assert_eq!(Button::DivideBy(7).press(16), 2);

    assert_eq!(Button::ReplaceChar { from: '1', to: '8' }.press(101), 808);
    assert_eq!(Button::ReplaceChar { from: '0', to: '8' }.press(0), 8);

    assert_eq!(Button::ReplaceWithOctal.press(123), 173);
    assert_eq!(Button::ReplaceWithOctal.press(173), 255);

    assert_eq!(Button::Backspace.press(26), 2);
    assert_eq!(Button::Backspace.press(2), 0);
}

const MAX_PRESSES: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Sequence {
    buttons: Vec<Button>,
    number: u64,
}

impl Sequence {
    fn empty() -> Self {
        Self {
            buttons: vec![],
            number: 0,
        }
    }

    fn add(&self, button: Button) -> Self {
        Self {
            buttons: {
                let mut buttons = self.buttons.clone();
                buttons.push(button);
                buttons
            },
            number: button.press(self.number),
        }
    }
}

fn solve(buttons: &[Button]) -> u64 {
    let mut seen = HashSet::<Sequence>::new();
    let mut queue = VecDeque::<Sequence>::new();

    queue.push_back(Sequence::empty());

    while let Some(seq) = queue.pop_front() {
        if seen.contains(&seq) {
            continue;
        }
        seen.insert(seq.clone());

        if seq.buttons.len() == MAX_PRESSES {
            continue;
        }

        println!("{seq:?}");

        for button in buttons {
            let next = seq.add(*button);
            queue.push_back(next);
        }
    }

    let mut numbers = seen.iter().map(|seq| seq.number).collect::<Vec<_>>();
    numbers.sort_unstable();
    numbers.dedup();
    numbers.into_iter().sum()
}

#[test]
fn test() {
    let buttons = [
        Button::Append(9),
        Button::MultiplyBy(9),
        Button::DivideBy(2),
        Button::ReplaceChar { from: '1', to: '9' },
        Button::ReplaceWithOctal,
        Button::Backspace,
    ];

    assert_eq!(solve(&buttons), 4268);
}
