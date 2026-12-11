fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input))
}

fn solve(input: &str) -> i64 {
    let insns = input
        .trim()
        .lines()
        .map(|line| line.trim())
        .map(Insn::parse)
        .collect::<Vec<_>>();

    let mut acc = 2026;
    for insn in insns {
        acc = insn.eval(acc);
    }
    acc
}

#[derive(Debug, Clone, Copy)]
enum Insn {
    Op(Op),
    Conditional(Op, Cond),
}

impl Insn {
    fn parse(mut s: &str) -> Self {
        s = s.strip_prefix("acc = ").unwrap();

        if let Some((op, cond)) = s.split_once(" if ") {
            Self::Conditional(Op::parse(op), Cond::parse(cond))
        } else {
            Self::Op(Op::parse(s))
        }
    }

    fn eval(self, acc: i64) -> i64 {
        match self {
            Insn::Op(op) => op.eval(acc),
            Insn::Conditional(op, cond) => {
                if cond.eval(acc) {
                    op.eval(acc)
                } else {
                    acc
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Add(Expr, Expr),
    Sub(Expr, Expr),
}

impl Op {
    fn parse(s: &str) -> Self {
        if let Some((lhs, rhs)) = s.split_once(" + ") {
            Self::Add(Expr::parse(lhs), Expr::parse(rhs))
        } else if let Some((lhs, rhs)) = s.split_once(" - ") {
            Self::Sub(Expr::parse(lhs), Expr::parse(rhs))
        } else {
            unreachable!("can't parse Op from {s:?}")
        }
    }

    fn eval(self, acc: i64) -> i64 {
        match self {
            Op::Add(lhs, rhs) => lhs.eval(acc).checked_add(rhs.eval(acc)).unwrap(),
            Op::Sub(lhs, rhs) => lhs.eval(acc).checked_sub(rhs.eval(acc)).unwrap(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Expr {
    Acc,
    Immediate(i64),
}

impl Expr {
    fn parse(s: &str) -> Self {
        if s == "acc" {
            Self::Acc
        } else {
            Self::Immediate(s.parse::<i64>().unwrap())
        }
    }

    fn eval(self, acc: i64) -> i64 {
        match self {
            Self::Acc => acc,
            Self::Immediate(n) => n,
        }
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

    fn eval(self, acc: i64) -> bool {
        match self {
            Self::AccGtThan(n) => acc > n,
            Self::AccLtThan(n) => acc < n,
        }
    }
}

#[test]
fn test() {
    assert_eq!(
        solve(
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
        "
        ),
        3545
    );
}
