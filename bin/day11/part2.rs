mod bound;
use bound::Bound;

mod range;
use range::Range;

fn main() {
    let input = include_str!("input1.txt");
    let ranges = solve(input);

    println!(
        "{}",
        ranges.iter().map(|range| range.len().unwrap()).sum::<u64>()
    )
}

fn solve(input: &str) -> Vec<Range> {
    let insns = input
        .trim()
        .lines()
        .map(|line| line.trim())
        .map(Insn::parse)
        .collect::<Vec<_>>();

    let mut outputs = vec![Range::new(Bound::Fixed(2026), Bound::Fixed(2026))];

    for insn in insns.into_iter().rev() {
        outputs = insn.inputs_for(outputs);
    }

    let mut outputs = outputs.into_iter().collect::<Vec<_>>();
    outputs.sort_unstable();
    outputs
}

#[derive(Debug, Clone, Copy)]
enum Insn {
    Op(Op),
    ConditionalOp(ConditionalOp),
}

impl Insn {
    fn parse(mut s: &str) -> Self {
        s = s.strip_prefix("acc = ").unwrap();

        if let Some((op, cond)) = s.split_once(" if ") {
            Self::ConditionalOp(ConditionalOp::parse(op, cond))
        } else {
            Self::Op(Op::parse(s))
        }
    }

    fn inputs_for(self, outputs: Vec<Range>) -> Vec<Range> {
        let mut inputs = vec![];
        for output in outputs {
            match self {
                Insn::Op(op) => {
                    let input = op.input_for(output);
                    inputs.push(input);
                }
                Insn::ConditionalOp(conditional_op) => {
                    for input in conditional_op.inputs_for(output).into_iter().flatten() {
                        inputs.push(input);
                    }
                }
            };
        }

        Self::merge(inputs)
    }

    fn merge(mut ranges: Vec<Range>) -> Vec<Range> {
        ranges.sort_unstable();
        let mut merged = vec![];
        for next in ranges.iter().copied() {
            let Some(prev) = merged.last_mut() else {
                merged.push(next);
                continue;
            };

            if prev.end() + 1 == next.start() {
                let union = Range::new(prev.start(), next.end());
                // println!("[++++] {prev:?} & {next:?} = {union:?}");
                *prev = union;
            } else if (*prev & next).is_some() {
                let union = Range::union_overlapping(*prev, next);
                // println!("[++++] {prev:?} & {next:?} = {union:?}");
                *prev = union;
            } else {
                // println!("[----] {prev:?} & {next:?} = none");
                merged.push(next);
            }
        }

        // println!("[MERGE] {} -> {}", ranges.len(), merged.len());

        merged
    }
}

#[derive(Debug, Clone, Copy)]
enum Op {
    AccPlusImm(i64),
    AccMinusImm(i64),
    ImmMinusAcc(i64),
}

impl Op {
    fn parse(s: &str) -> Self {
        let [lhs, sign, rhs] = s.split(' ').collect::<Vec<_>>().try_into().unwrap();

        match (lhs, sign, rhs) {
            ("acc", "+", arg) | (arg, "+", "acc") => Self::AccPlusImm(arg.parse().unwrap()),

            ("acc", "-", arg) => Self::AccMinusImm(arg.parse().unwrap()),
            (arg, "-", "acc") => Self::ImmMinusAcc(arg.parse().unwrap()),

            _ => unreachable!("can't parse Op lhs={lhs:?} sign={sign:?} rhs={rhs:?} "),
        }
    }

    fn input_for(self, output: Range) -> Range {
        match self {
            Self::AccPlusImm(n) => {
                // acc(input) + imm(n) = output
                // input = output - n
                output - n
            }
            Self::AccMinusImm(n) => {
                // acc(input) - imm(n) = output
                // input = output + n
                output + n
            }
            Self::ImmMinusAcc(n) => {
                // imm(n) - acc(input) = output
                // input = n - output
                (-output) + n
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct ConditionalOp {
    op: Op,
    cond: Cond,
}

impl ConditionalOp {
    fn parse(op: &str, cond: &str) -> Self {
        Self {
            op: Op::parse(op),
            cond: Cond::parse(cond),
        }
    }

    fn inputs_for(self, output: Range) -> [Option<Range>; 2] {
        let (truthy, falsey) = self.cond.split_into_thruthy_falsey();

        let one = {
            // output = op(input) if cond(input) -- cond is true
            // input = range(cond) & op.inputs_for(output)
            self.op.input_for(output) & truthy
        };
        let two = {
            // output = input
            output & falsey
        };

        [one, two]
    }
}

#[derive(Debug, Clone, Copy)]
enum Cond {
    AccGtThan(i64),
    AccLtThan(i64),
}

impl Cond {
    fn parse(mut s: &str) -> Self {
        s = s.strip_prefix("acc ").unwrap();
        let (sign, arg) = s.split_once(' ').unwrap();
        let arg = arg.parse::<i64>().unwrap();
        match sign {
            "<" => Self::AccLtThan(arg),
            ">" => Self::AccGtThan(arg),
            _ => unreachable!("can't parse Cond from {s:?}"),
        }
    }

    fn split_into_thruthy_falsey(self) -> (Range, Range) {
        match self {
            Self::AccGtThan(n) => {
                let falsey = Range::new(Bound::MinusInf, Bound::Fixed(n));
                let truthy = Range::new(Bound::Fixed(n + 1), Bound::PlusInf);
                (truthy, falsey)
            }
            Self::AccLtThan(n) => {
                let truthy = Range::new(Bound::MinusInf, Bound::Fixed(n - 1));
                let falsey = Range::new(Bound::Fixed(n), Bound::PlusInf);
                (truthy, falsey)
            }
        }
    }
}

#[test]
fn test() {
    let ranges = solve(
        "
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359
    ",
    );

    let lengths = ranges.iter().map(|range| range.len().unwrap()).sum::<u64>();

    let solutions = ranges
        .into_iter()
        .flat_map(|range| {
            let start = range.start().fixed().unwrap();
            let end = range.end().fixed().unwrap();
            (start..=end).into_iter()
        })
        .collect::<Vec<_>>();

    assert_eq!(
        solutions,
        [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507
        ]
    );

    assert_eq!(lengths, 40);
}
